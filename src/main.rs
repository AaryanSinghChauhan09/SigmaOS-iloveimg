#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "iloveimg", about = "SigmaOS iLoveIMG processor")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("iloveimg: no entries configured."),
        Commands::Status => println!("iloveimg: ready."),
    }
}
