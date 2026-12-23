mod cli;
mod commands;
mod config;
mod constants;
mod errors;
mod parser;

use clap::Parser;
use cli::{Cli, Commands};

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    match Cli::parse().command {
        Commands::Init {
            project_path,
            name,
            use_c,
        } => {
            commands::init::execute_init_command(
                &project_path,
                name.as_deref(),
                use_c,
            )?;
        }
    }

    Ok(())
}