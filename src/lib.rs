//! Scaffold a standalone Rune workspace (desktop, Android, and web) with OpenCode kit aesthetics.

pub mod args;
pub mod generate;
pub mod name;
pub mod pins;
pub mod scaffold;
pub mod skills;
pub mod template;

use anyhow::Result;
use args::{Cli, Command};

/// Strip the `create-rune-app` token Cargo inserts when invoking `cargo create-rune-app`.
pub fn normalize_argv(mut argv: Vec<String>) -> Vec<String> {
    if argv.len() >= 2 && argv[1] == "create-rune-app" {
        argv.remove(1);
    }
    argv
}

/// Parse argv (including program name) and run the scaffolder or generator.
pub fn run(argv: &[String]) -> Result<()> {
    let cli = Cli::parse_from(argv);
    match cli.command {
        Some(Command::Generate(args)) => generate::run(args),
        None => scaffold::run(cli),
    }
}
