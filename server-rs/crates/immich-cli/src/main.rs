#![forbid(unsafe_code)]

mod admin;
mod healthcheck;
mod ml;
mod serve;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "immich", version, about = "Immich server")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Serve,
    Healthcheck,
    Ml {
        #[arg(long, hide = true)]
        exit_on_stdin_close: bool,
    },
    #[command(name = "immich-admin", disable_help_flag = true)]
    ImmichAdmin {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 0..)]
        args: Vec<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("Failed to start the async runtime: {error}");
            return ExitCode::FAILURE;
        }
    };
    match cli.command {
        Command::Serve => match runtime.block_on(serve::run()) {
            Ok(code) => code,
            Err(error) => {
                eprintln!("{error:#}");
                tracing::error!(target: "Bootstrap", "{error:#}");
                ExitCode::FAILURE
            }
        },
        Command::Healthcheck => runtime.block_on(healthcheck::run()),
        Command::Ml {
            exit_on_stdin_close,
        } => runtime.block_on(ml::run(exit_on_stdin_close)),
        Command::ImmichAdmin { args } => runtime.block_on(admin::run(args)),
    }
}
