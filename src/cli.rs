use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "sail", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Init {
        #[arg(default_value = ".")]
        project_path: String,

        #[arg(short, long)]
        name: Option<String>,

        #[arg(long)]
        use_c: bool,
    },
}