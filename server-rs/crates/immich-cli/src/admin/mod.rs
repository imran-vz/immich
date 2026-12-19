mod commander;
mod config;
mod db;
mod inspect;
mod maintenance;
mod prompt;
mod schema;
mod users;

use std::fmt::Display;
use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use immich_core::crypto::{SALT_ROUNDS, hash_bcrypt, random_bytes_as_text};
use immich_core::enums::SystemMetadataKey;
use immich_core::env::Env;
use immich_db::Db;
use immich_db::ledger::{self, LedgerState};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgConnectOptions;

use commander::{Command, Parsed};
use prompt::Prompter;

pub const APP_RESTART_CHANNEL: &str = "immich_app_restart";
const POOL_SIZE: u32 = 2;
const RANDOM_PASSWORD_BYTES: usize = 24;

#[derive(Debug, thiserror::Error)]
enum CommandError {
    #[error("Error: {0}")]
    Message(String),
    #[error("{0}")]
    Prompt(#[from] prompt::PromptError),
    #[error("Error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Error: {0}")]
    Other(#[from] anyhow::Error),
    #[error("Error: {0}")]
    Crypto(#[from] immich_core::crypto::CryptoError),
}

impl CommandError {
    fn message(text: &str) -> Self {
        Self::Message(text.to_owned())
    }
}

type CommandResult<T = ()> = Result<T, CommandError>;

struct Context {
    env: Env,
    pool: PgPool,
    options: PgConnectOptions,
    prompter: Prompter,
}

fn out(text: impl Display) {
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "{text}");
    let _ = stdout.flush();
}

fn err(text: impl Display) {
    let mut stderr = std::io::stderr().lock();
    let _ = writeln!(stderr, "{text}");
    let _ = stderr.flush();
}

fn js_truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(value)) => *value,
        Some(Value::Number(number)) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_) | Value::Object(_)) => true,
    }
}

async fn system_metadata_flag(
    pool: &PgPool,
    key: SystemMetadataKey,
    flag: &str,
) -> CommandResult<(bool, Option<Value>)> {
    let state = db::get_system_metadata(pool, key.as_str()).await?;
    let enabled = js_truthy(state.as_ref().and_then(|state| state.get(flag)));
    Ok((enabled, state))
}

async fn prompt_email(ctx: &mut Context) -> CommandResult<String> {
    let email = ctx
        .prompter
        .input("Please enter the user email: ", |value| value)
        .await;
    ctx.prompter.release()?;
    Ok(email?)
}

async fn grant_admin(ctx: &mut Context, is_admin: bool) -> CommandResult {
    let email = prompt_email(ctx).await?;
    let id = db::get_by_email(&ctx.pool, &email)
        .await?
        .ok_or_else(|| CommandError::message("User does not exist"))?;
    db::update_is_admin(&ctx.pool, id, is_admin).await?;
    if is_admin {
        out(format!("Admin access has been granted to {email}"));
    } else {
        out(format!("Admin access has been revoked from {email}"));
    }
    Ok(())
}

async fn list_users(ctx: &mut Context) -> CommandResult {
    let users = db::get_list_with_deleted(&ctx.pool).await?;
    let value = inspect::JsValue::Array(users.iter().map(users::map_user_admin).collect());
    out(inspect::inspect(&value, colors_enabled()));
    Ok(())
}

fn colors_enabled() -> bool {
    std::io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none()
        && std::env::var("TERM").map_or(true, |term| term != "dumb")
}

async fn reset_admin_password(ctx: &mut Context) -> CommandResult {
    let admin = db::get_admin(&ctx.pool)
        .await?
        .ok_or_else(|| CommandError::message("Admin account does not exist"))?;
    out(format!(
        "Found Admin:\n- ID={}\n- OAuth ID={}\n- Email={}\n- Name={}",
        admin.id,
        admin.oauth_id.as_deref().unwrap_or_default(),
        admin.email,
        admin.name
    ));
    let provided = ctx
        .prompter
        .input("Please choose a new password (optional)", |value| value)
        .await?;
    let invalidate_sessions = ctx
        .prompter
        .confirm("Invalidate existing sessions?", true)
        .await;
    ctx.prompter.release()?;
    let invalidate_sessions = invalidate_sessions?;
    let password = if provided.is_empty() {
        random_bytes_as_text(RANDOM_PASSWORD_BYTES)
    } else {
        provided.clone()
    };
    let hashed = hash_bcrypt(password.as_bytes(), SALT_ROUNDS).await?;
    db::update_password(&ctx.pool, admin.id, &hashed).await?;
    if invalidate_sessions {
        db::invalidate_all_sessions(&ctx.pool, admin.id).await?;
    }
    if provided.is_empty() {
        out(format!(
            "The admin password has been updated to:\n{password}"
        ));
    } else {
        out("The admin password has been updated.");
    }
    Ok(())
}

async fn set_login(ctx: &mut Context, field: config::BooleanField, enabled: bool) -> CommandResult {
    config::set_boolean(&ctx.pool, &ctx.env, field, enabled).await?;
    Ok(())
}

async fn enable_maintenance_mode(ctx: &mut Context) -> CommandResult {
    let base_url = config::external_domain(&ctx.pool, &ctx.env).await?;
    let (enabled, state) = system_metadata_flag(
        &ctx.pool,
        SystemMetadataKey::MaintenanceMode,
        "isMaintenanceMode",
    )
    .await?;
    if enabled {
        let secret = state
            .as_ref()
            .and_then(|state| state.get("secret"))
            .map(|secret| match secret {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            })
            .unwrap_or_else(|| "undefined".to_owned());
        out("The server is already in maintenance mode!");
        out(format!(
            "\nLog in using the following URL:\n{}",
            maintenance::login_url(&base_url, &secret)?
        ));
        return Ok(());
    }
    let secret = maintenance::generate_secret();
    db::set_system_metadata(
        &ctx.pool,
        SystemMetadataKey::MaintenanceMode.as_str(),
        &json!({ "isMaintenanceMode": true, "secret": secret, "action": { "action": "start" } }),
    )
    .await?;
    db::notify_app_restart(&ctx.pool, &json!({ "isMaintenanceMode": true })).await?;
    out("Maintenance mode has been enabled.");
    out(format!(
        "\nLog in using the following URL:\n{}",
        maintenance::login_url(&base_url, &secret)?
    ));
    Ok(())
}

async fn disable_maintenance_mode(ctx: &mut Context) -> CommandResult {
    let (enabled, _) = system_metadata_flag(
        &ctx.pool,
        SystemMetadataKey::MaintenanceMode,
        "isMaintenanceMode",
    )
    .await?;
    if !enabled {
        out("The server is already out of maintenance mode!");
        return Ok(());
    }
    let state = json!({ "isMaintenanceMode": false });
    db::set_system_metadata(
        &ctx.pool,
        SystemMetadataKey::MaintenanceMode.as_str(),
        &state,
    )
    .await?;
    db::notify_app_restart(&ctx.pool, &state).await?;
    out("Maintenance mode has been disabled.");
    Ok(())
}

async fn enable_setup(ctx: &mut Context) -> CommandResult {
    let (complete, _) =
        system_metadata_flag(&ctx.pool, SystemMetadataKey::Setup, "isComplete").await?;
    if !complete {
        out("Setup is already enabled!");
        return Ok(());
    }
    db::delete_system_metadata(&ctx.pool, SystemMetadataKey::Setup.as_str()).await?;
    out("Setup has been enabled.");
    Ok(())
}

async fn disable_setup(ctx: &mut Context) -> CommandResult {
    let (complete, _) =
        system_metadata_flag(&ctx.pool, SystemMetadataKey::Setup, "isComplete").await?;
    if complete {
        out("Setup is already disabled!");
        return Ok(());
    }
    db::set_system_metadata(
        &ctx.pool,
        SystemMetadataKey::Setup.as_str(),
        &json!({ "isComplete": true }),
    )
    .await?;
    out("Setup has been disabled.");
    Ok(())
}

async fn show_sample_paths(ctx: &Context, hint: Option<&str>) -> CommandResult {
    let paths = db::get_file_samples(&ctx.pool).await?;
    if paths.is_empty() {
        return Ok(());
    }
    let hint = hint.map(|hint| format!(" ({hint})")).unwrap_or_default();
    let mut message = format!("  Examples from the database{hint}:\n");
    for path in paths {
        message.push_str(&format!("  - {path}\n"));
    }
    out(format!("\n{message}"));
    Ok(())
}

fn media_location_prompt(which: &str, current: &str) -> String {
    let suffix = if current.is_empty() {
        String::new()
    } else {
        format!(" [{current}]")
    };
    format!("Enter the {which} value of IMMICH_MEDIA_LOCATION:{suffix}")
}

fn escape_regex(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 1);
    escaped.push('^');
    for c in value.chars() {
        if "-[]{}()*+?.,\\^$|#".contains(c) || c.is_whitespace() {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

const MEDIA_LOCATION_SUCCESS: &str =
    "Matching database file paths were updated successfully! \u{1f389}

  You may now set IMMICH_MEDIA_LOCATION={new} and restart!

  (please remember to update applicable volume mounts e.g
    services:
      immich-server:
        ...
        volumes:
          - ${UPLOAD_LOCATION}:/data
        ...
  )";

async fn change_media_location(ctx: &mut Context) -> CommandResult {
    show_sample_paths(ctx, None).await?;
    let current = std::env::var("IMMICH_MEDIA_LOCATION").unwrap_or_default();
    let fallback = |value: String| {
        if value.is_empty() {
            current.clone()
        } else {
            value
        }
    };
    let old_value = ctx
        .prompter
        .input(&media_location_prompt("previous", &current), fallback)
        .await?;
    let new_value = ctx
        .prompter
        .input(&media_location_prompt("new", &current), fallback)
        .await;
    ctx.prompter.release()?;
    let new_value = new_value?;

    let source_folder = old_value
        .strip_prefix("./")
        .unwrap_or(&old_value)
        .to_owned();
    let target_folder = new_value.clone();
    if !target_folder.starts_with('/') {
        return Err(CommandError::message(
            "Target media location must be an absolute path",
        ));
    }
    out(format!(
        "\n  Previous value: {old_value}\n  Current value:  {new_value}\n\n  Changing  from \"{source_folder}/*\" to \"{target_folder}/*\"\n"
    ));
    let confirmed = ctx
        .prompter
        .input("Do you want to proceed? [Y/n]", |value| {
            matches!(value.to_lowercase().as_str(), "yes" | "y")
        })
        .await;
    ctx.prompter.release()?;
    let confirmed = confirmed?;
    if confirmed {
        let source = source_folder.strip_suffix('/').unwrap_or(&source_folder);
        let target = target_folder.strip_suffix('/').unwrap_or(&target_folder);
        db::migrate_file_paths(&ctx.pool, &escape_regex(source), target).await?;
    }
    let message = if confirmed {
        MEDIA_LOCATION_SUCCESS.replace("{new}", &new_value)
    } else {
        "No rows were updated".to_owned()
    };
    out(format!("\n  {message}\n"));
    show_sample_paths(ctx, Some("after")).await?;
    Ok(())
}

async fn schema_check(ctx: &mut Context) -> CommandResult {
    let report = schema::report(&ctx.pool, &ctx.options).await?;
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(report.as_bytes());
    let _ = stdout.flush();
    Ok(())
}

fn failure_message(command: Command) -> Option<&'static str> {
    match command {
        Command::ResetAdminPassword => Some("Unable to reset admin password"),
        Command::ListUsers => Some("Unable to load users"),
        Command::GrantAdmin => Some("Unable to grant admin access to user"),
        Command::RevokeAdmin => Some("Unable to revoke admin access from user"),
        Command::ChangeMediaLocation => Some("Unable to update database file paths."),
        Command::SchemaCheck => Some("Unable to debug migrations"),
        _ => None,
    }
}

async fn execute(ctx: &mut Context, command: Command) -> CommandResult {
    match command {
        Command::ResetAdminPassword => reset_admin_password(ctx).await,
        Command::EnablePasswordLogin => {
            set_login(ctx, config::PASSWORD_LOGIN_ENABLED, true).await?;
            out("Password login has been enabled.");
            Ok(())
        }
        Command::DisablePasswordLogin => {
            set_login(ctx, config::PASSWORD_LOGIN_ENABLED, false).await?;
            out("Password login has been disabled.");
            Ok(())
        }
        Command::EnableOAuthLogin => {
            set_login(ctx, config::OAUTH_ENABLED, true).await?;
            out("OAuth login has been enabled.");
            Ok(())
        }
        Command::DisableOAuthLogin => {
            set_login(ctx, config::OAUTH_ENABLED, false).await?;
            out("OAuth login has been disabled.");
            Ok(())
        }
        Command::EnableMaintenanceMode => enable_maintenance_mode(ctx).await,
        Command::DisableMaintenanceMode => disable_maintenance_mode(ctx).await,
        Command::ListUsers => list_users(ctx).await,
        Command::GrantAdmin => grant_admin(ctx, true).await,
        Command::RevokeAdmin => grant_admin(ctx, false).await,
        Command::ChangeMediaLocation => change_media_location(ctx).await,
        Command::SchemaCheck => schema_check(ctx).await,
        Command::SetupEnable => enable_setup(ctx).await,
        Command::SetupDisable => disable_setup(ctx).await,
        Command::Version => {
            print_version();
            Ok(())
        }
    }
}

fn print_version() {
    let version = immich_services::version::server_version();
    out(format!(
        "v{}.{}.{}",
        version.major, version.minor, version.patch
    ));
}

async fn connect(env: &Env, command: Command) -> anyhow::Result<(PgPool, PgConnectOptions)> {
    let options = Db::connect_options(env)?;
    let pool = immich_db::pool::connect_pool(&options, POOL_SIZE).await?;
    if command != Command::SchemaCheck {
        match ledger::check_ledger(&pool).await {
            Ok(LedgerState::Current { .. }) => {}
            Ok(LedgerState::Fresh) => {
                pool.close().await;
                anyhow::bail!(
                    "The database has not been initialized yet. Start the server once to create the schema, then run this command again."
                );
            }
            Err(error) => {
                pool.close().await;
                return Err(error.into());
            }
        }
    }
    Ok((pool, options))
}

async fn run_command(command: Command) -> ExitCode {
    if command == Command::Version {
        print_version();
        return ExitCode::SUCCESS;
    }
    let env = match Env::from_process() {
        Ok(env) => env,
        Err(error) => {
            err(format!("Invalid environment: {error}"));
            return ExitCode::FAILURE;
        }
    };
    let (pool, options) = match connect(&env, command).await {
        Ok(connected) => connected,
        Err(error) => {
            err(&error);
            return ExitCode::FAILURE;
        }
    };
    let mut ctx = Context {
        env,
        pool,
        options,
        prompter: Prompter::new(),
    };
    if let Err(error) = execute(&mut ctx, command).await {
        err(&error);
        if let Some(message) = failure_message(command) {
            err(message);
        }
    }
    ctx.pool.close().await;
    ExitCode::SUCCESS
}

pub async fn run(args: Vec<String>) -> ExitCode {
    match commander::parse(&args) {
        Parsed::Stdout(text) => {
            let mut stdout = std::io::stdout().lock();
            let _ = stdout.write_all(text.as_bytes());
            let _ = stdout.flush();
            ExitCode::SUCCESS
        }
        Parsed::Stderr(text) => {
            let mut stderr = std::io::stderr().lock();
            let _ = stderr.write_all(text.as_bytes());
            let _ = stderr.flush();
            ExitCode::FAILURE
        }
        Parsed::Run(command) => run_command(command).await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_regex_like_node() {
        assert_eq!(escape_regex("/data"), "^/data");
        assert_eq!(escape_regex("/my photos/a.b"), "^/my\\ photos/a\\.b");
        assert_eq!(escape_regex("[x]-(y)"), "^\\[x\\]\\-\\(y\\)");
    }

    #[test]
    fn truthiness_matches_js() {
        assert!(!js_truthy(None));
        assert!(!js_truthy(Some(&json!(false))));
        assert!(!js_truthy(Some(&json!(0))));
        assert!(!js_truthy(Some(&json!(""))));
        assert!(js_truthy(Some(&json!(true))));
        assert!(js_truthy(Some(&json!("x"))));
        assert!(js_truthy(Some(&json!({}))));
    }

    #[test]
    fn media_location_prompts() {
        assert_eq!(
            media_location_prompt("previous", ""),
            "Enter the previous value of IMMICH_MEDIA_LOCATION:"
        );
        assert_eq!(
            media_location_prompt("new", "/data"),
            "Enter the new value of IMMICH_MEDIA_LOCATION: [/data]"
        );
    }
}
