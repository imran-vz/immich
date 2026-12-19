const MAX_DISTANCE: usize = 3;
const MIN_SIMILARITY: f64 = 0.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    ResetAdminPassword,
    EnablePasswordLogin,
    DisablePasswordLogin,
    EnableMaintenanceMode,
    DisableMaintenanceMode,
    EnableOAuthLogin,
    DisableOAuthLogin,
    ListUsers,
    Version,
    GrantAdmin,
    RevokeAdmin,
    ChangeMediaLocation,
    SchemaCheck,
    SetupEnable,
    SetupDisable,
}

pub const COMMANDS: [Command; 15] = [
    Command::ResetAdminPassword,
    Command::EnablePasswordLogin,
    Command::DisablePasswordLogin,
    Command::EnableMaintenanceMode,
    Command::DisableMaintenanceMode,
    Command::EnableOAuthLogin,
    Command::DisableOAuthLogin,
    Command::ListUsers,
    Command::Version,
    Command::GrantAdmin,
    Command::RevokeAdmin,
    Command::ChangeMediaLocation,
    Command::SchemaCheck,
    Command::SetupEnable,
    Command::SetupDisable,
];

impl Command {
    pub const fn name(self) -> &'static str {
        match self {
            Command::ResetAdminPassword => "reset-admin-password",
            Command::EnablePasswordLogin => "enable-password-login",
            Command::DisablePasswordLogin => "disable-password-login",
            Command::EnableMaintenanceMode => "enable-maintenance-mode",
            Command::DisableMaintenanceMode => "disable-maintenance-mode",
            Command::EnableOAuthLogin => "enable-oauth-login",
            Command::DisableOAuthLogin => "disable-oauth-login",
            Command::ListUsers => "list-users",
            Command::Version => "version",
            Command::GrantAdmin => "grant-admin",
            Command::RevokeAdmin => "revoke-admin",
            Command::ChangeMediaLocation => "change-media-location",
            Command::SchemaCheck => "schema-check",
            Command::SetupEnable => "setup-enable",
            Command::SetupDisable => "setup-disable",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Command::ResetAdminPassword => "Reset the admin password",
            Command::EnablePasswordLogin => "Enable password login",
            Command::DisablePasswordLogin => "Disable password login",
            Command::EnableMaintenanceMode => {
                "Enable maintenance mode or regenerate the maintenance token"
            }
            Command::DisableMaintenanceMode => "Disable maintenance mode",
            Command::EnableOAuthLogin => "Enable OAuth login",
            Command::DisableOAuthLogin => "Disable OAuth login",
            Command::ListUsers => "List Immich users",
            Command::Version => "Print Immich version",
            Command::GrantAdmin => "Grant admin privileges to a user (by email)",
            Command::RevokeAdmin => "Revoke admin privileges from a user (by email)",
            Command::ChangeMediaLocation => {
                "Change database file paths to align with a new media location"
            }
            Command::SchemaCheck => "Verify database migrations and check for schema drift",
            Command::SetupEnable => "Make the initial admin setup available again",
            Command::SetupDisable => "Mark the initial admin setup as complete",
        }
    }

    fn find(name: &str) -> Option<Self> {
        COMMANDS.into_iter().find(|command| command.name() == name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parsed {
    Run(Command),
    Stdout(String),
    Stderr(String),
}

const HELP_WIDTH: usize = 80;
const HELP_FLAGS: &str = "-h, --help";
const HELP_DESCRIPTION: &str = "display help for command";

fn wrap_description(text: &str, indent: usize) -> String {
    let available = HELP_WIDTH.saturating_sub(indent).saturating_sub(1);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split(' ') {
        if !current.is_empty() && current.len() + 1 + word.len() > available {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    lines.push(current);
    lines.join(&format!("\n{}", " ".repeat(indent)))
}

fn help_items(items: &[(&str, &str)], width: usize) -> String {
    items
        .iter()
        .map(|(term, description)| {
            format!(
                "  {term:<width$}  {}",
                wrap_description(description, width + 4)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn main_help() -> String {
    let options = [(HELP_FLAGS, HELP_DESCRIPTION)];
    let mut commands: Vec<(&str, &str)> = COMMANDS
        .iter()
        .map(|command| (command.name(), command.description()))
        .collect();
    commands.push(("help [command]", HELP_DESCRIPTION));
    let width = options
        .iter()
        .chain(commands.iter())
        .map(|(term, _)| term.len())
        .max()
        .unwrap_or(0);
    format!(
        "Usage: main [options] [command]\n\nOptions:\n{}\n\nCommands:\n{}\n",
        help_items(&options, width),
        help_items(&commands, width)
    )
}

pub fn command_help(command: Command) -> String {
    let options = help_items(&[(HELP_FLAGS, HELP_DESCRIPTION)], HELP_FLAGS.len());
    format!(
        "Usage: main {} [options]\n\n{}\n\nOptions:\n{options}\n",
        command.name(),
        command.description()
    )
}

fn edit_distance(a: &[char], b: &[char]) -> usize {
    if a.len().abs_diff(b.len()) > MAX_DISTANCE {
        return a.len().max(b.len());
    }
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for j in 1..=b.len() {
        for i in 1..=a.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}

fn suggest_similar(word: &str, candidates: &[&str]) -> String {
    let searching_options = word.starts_with("--");
    let word: Vec<char> = if searching_options {
        word[2..].chars().collect()
    } else {
        word.chars().collect()
    };
    let mut similar: Vec<String> = Vec::new();
    let mut best = MAX_DISTANCE;
    for candidate in candidates {
        let candidate = if searching_options {
            candidate.trim_start_matches("--")
        } else {
            candidate
        };
        if candidate.chars().count() <= 1 {
            continue;
        }
        let chars: Vec<char> = candidate.chars().collect();
        let distance = edit_distance(&word, &chars);
        let length = word.len().max(chars.len());
        let similarity = (length as f64 - distance as f64) / length as f64;
        if similarity > MIN_SIMILARITY {
            if distance < best {
                best = distance;
                similar = vec![candidate.to_owned()];
            } else if distance == best {
                similar.push(candidate.to_owned());
            }
        }
    }
    similar.sort();
    if searching_options {
        similar = similar
            .into_iter()
            .map(|item| format!("--{item}"))
            .collect();
    }
    match similar.len() {
        0 => String::new(),
        1 => format!("\n(Did you mean {}?)", similar[0]),
        _ => format!("\n(Did you mean one of {}?)", similar.join(", ")),
    }
}

fn unknown_option(flag: &str) -> Parsed {
    let suggestion = if flag.starts_with("--") {
        suggest_similar(flag, &["--help"])
    } else {
        String::new()
    };
    Parsed::Stderr(format!("error: unknown option '{flag}'{suggestion}\n"))
}

fn is_help(arg: &str) -> bool {
    arg == "-h" || arg == "--help"
}

fn is_option(arg: &str) -> bool {
    arg.len() > 1 && arg.starts_with('-')
}

fn parse_subcommand(command: Command, args: &[String]) -> Parsed {
    for arg in args {
        if arg == "--" {
            break;
        }
        if is_help(arg) {
            return Parsed::Stdout(command_help(command));
        }
        if is_option(arg) {
            return unknown_option(arg);
        }
    }
    Parsed::Run(command)
}

pub fn parse(args: &[String]) -> Parsed {
    let Some(first) = args.first() else {
        return Parsed::Stderr(main_help());
    };
    if is_help(first) {
        return Parsed::Stdout(main_help());
    }
    if first == "help" {
        return match args.get(1) {
            None => Parsed::Stdout(main_help()),
            Some(name) => match Command::find(name) {
                Some(command) => Parsed::Stdout(command_help(command)),
                None => Parsed::Stderr(main_help()),
            },
        };
    }
    if is_option(first) {
        return unknown_option(first);
    }
    match Command::find(first) {
        Some(command) => parse_subcommand(command, &args[1..]),
        None => {
            let mut candidates: Vec<&str> = COMMANDS.iter().map(|command| command.name()).collect();
            candidates.push("help");
            let suggestion = suggest_similar(first, &candidates);
            Parsed::Stderr(format!("error: unknown command '{first}'{suggestion}\n"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NODE_HELP: &str = "Usage: main [options] [command]

Options:
  -h, --help                display help for command

Commands:
  reset-admin-password      Reset the admin password
  enable-password-login     Enable password login
  disable-password-login    Disable password login
  enable-maintenance-mode   Enable maintenance mode or regenerate the
                            maintenance token
  disable-maintenance-mode  Disable maintenance mode
  enable-oauth-login        Enable OAuth login
  disable-oauth-login       Disable OAuth login
  list-users                List Immich users
  version                   Print Immich version
  grant-admin               Grant admin privileges to a user (by email)
  revoke-admin              Revoke admin privileges from a user (by email)
  change-media-location     Change database file paths to align with a new
                            media location
  schema-check              Verify database migrations and check for schema
                            drift
  setup-enable              Make the initial admin setup available again
  setup-disable             Mark the initial admin setup as complete
  help [command]            display help for command
";

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn main_help_matches_commander() {
        assert_eq!(main_help(), NODE_HELP);
        assert_eq!(parse(&[]), Parsed::Stderr(NODE_HELP.to_owned()));
        assert_eq!(
            parse(&args(&["--help"])),
            Parsed::Stdout(NODE_HELP.to_owned())
        );
        assert_eq!(
            parse(&args(&["help", "foo"])),
            Parsed::Stderr(NODE_HELP.to_owned())
        );
    }

    #[test]
    fn command_help_matches_commander() {
        let expected = "Usage: main list-users [options]\n\nList Immich users\n\nOptions:\n  -h, --help  display help for command\n";
        assert_eq!(
            parse(&args(&["list-users", "--help"])),
            Parsed::Stdout(expected.to_owned())
        );
        assert_eq!(
            parse(&args(&["help", "list-users"])),
            Parsed::Stdout(expected.to_owned())
        );
    }

    #[test]
    fn errors_match_commander() {
        assert_eq!(
            parse(&args(&["list-user"])),
            Parsed::Stderr(
                "error: unknown command 'list-user'\n(Did you mean list-users?)\n".to_owned()
            )
        );
        assert_eq!(
            parse(&args(&["setup"])),
            Parsed::Stderr("error: unknown command 'setup'\n".to_owned())
        );
        assert_eq!(
            parse(&args(&["grant"])),
            Parsed::Stderr("error: unknown command 'grant'\n".to_owned())
        );
        assert_eq!(
            parse(&args(&["versio"])),
            Parsed::Stderr("error: unknown command 'versio'\n(Did you mean version?)\n".to_owned())
        );
        assert_eq!(
            parse(&args(&["--hel"])),
            Parsed::Stderr("error: unknown option '--hel'\n(Did you mean --help?)\n".to_owned())
        );
        assert_eq!(
            parse(&args(&["version", "-x"])),
            Parsed::Stderr("error: unknown option '-x'\n".to_owned())
        );
        assert_eq!(
            parse(&args(&["-V"])),
            Parsed::Stderr("error: unknown option '-V'\n".to_owned())
        );
        assert_eq!(
            parse(&args(&["list-users", "extra"])),
            Parsed::Run(Command::ListUsers)
        );
        assert_eq!(
            parse(&args(&["list-users", "--", "--foo"])),
            Parsed::Run(Command::ListUsers)
        );
    }
}
