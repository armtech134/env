mod envstore;

use clap::{Parser, Subcommand};

const DISPLAY_VERSION: &str = "27.01.01";

#[derive(Parser)]
#[command(name = "env", version = DISPLAY_VERSION, about = "Manage Windows user environment variables", disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new user environment variable
    New { name: String, value: String },
    /// Overwrite an existing user environment variable
    Edit { name: String, value: String },
    /// Append a value to an existing user environment variable
    Append { name: String, value: String },
    /// Print a user environment variable's value
    Get { name: String },
    /// Remove a user environment variable
    Rm { name: String },
}

fn resolve_value(value: &str) -> Result<String, std::io::Error> {
    if value == "." {
        std::env::current_dir().map(|path| path.to_string_lossy().into_owned())
    } else {
        Ok(value.to_owned())
    }
}

fn get_output_lines(value: &str) -> Vec<String> {
    let mut lines = value.split(';').map(str::to_owned).collect::<Vec<_>>();
    if lines.len() > 1 {
        lines.push(format!("Displayed {} values.", lines.len()));
    }
    lines
}

fn main() {
    if let Err(error) = run(Cli::parse()) {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Commands::New { name, value } => {
            envstore::create(&name, &resolve_value(&value).map_err(|e| e.to_string())?)
                .map_err(|error| error.to_string())?;
            println!("Created environment variable: {name}");
        }
        Commands::Edit { name, value } => {
            envstore::update(&name, &resolve_value(&value).map_err(|e| e.to_string())?)
                .map_err(|error| error.to_string())?;
            println!("Updated environment variable: {name}");
        }
        Commands::Append { name, value } => {
            envstore::append(&name, &resolve_value(&value).map_err(|e| e.to_string())?)
                .map_err(|error| error.to_string())?;
            println!("Appended value to environment variable: {name}");
        }
        Commands::Get { name } => {
            let value = envstore::get(&name).map_err(|error| error.to_string())?;
            for line in get_output_lines(&value) {
                println!("{line}");
            }
        }
        Commands::Rm { name } => {
            envstore::remove(&name).map_err(|error| error.to_string())?;
            println!("Removed environment variable: {name}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_resolves_to_current_directory() {
        let expected = std::env::current_dir().unwrap();
        assert_eq!(resolve_value(".").unwrap(), expected.to_string_lossy());
    }

    #[test]
    fn other_value_is_preserved() {
        assert_eq!(resolve_value("C:\\Projects").unwrap(), "C:\\Projects");
    }

    #[test]
    fn get_lists_values_then_reports_count_when_multiple() {
        assert_eq!(
            get_output_lines("C:\\Tools;C:\\Projects\\bin"),
            ["C:\\Tools", "C:\\Projects\\bin", "Displayed 2 values."]
        );
    }

    #[test]
    fn get_keeps_single_value_output_unchanged() {
        assert_eq!(get_output_lines("C:\\Tools"), ["C:\\Tools"]);
    }
}
