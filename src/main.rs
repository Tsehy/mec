mod cli;
mod commands;
mod domain;
mod embed;
mod history;

use clap::Parser;
use cli::{Cli, CliCommands};

const SEASON_JSON: &str = "season.json";
const HISTORY_JSON: &str = "history.json";

fn main() -> anyhow::Result<()> {
    match Cli::parse().command() {
        CliCommands::New(args) => commands::new::run(args)?,
        CliCommands::Init(args) => commands::init::run(args)?,
        CliCommands::AddPlayer(args) => commands::add_player::run(&args)?,
        CliCommands::AddGame(args) => commands::add_game::run(args)?,
        CliCommands::Display(args) => commands::display::run(args)?,
        CliCommands::Export(args) => commands::export::run(args)?,
        CliCommands::History(args) => commands::history::run(args)?,
        CliCommands::Undo => commands::undo::run()?,
        CliCommands::Redo => commands::redo::run()?,
    }
    Ok(())
}
