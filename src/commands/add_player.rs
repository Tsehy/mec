use crate::cli::AddPlayerArgs;
use crate::domain::{DomainError, Season, get_folder_name};
use crate::history::event::EventAction;
use crate::history::player_created::PlayerCreated;
use crate::history::{History, HistoryError};

#[derive(Debug, thiserror::Error)]
pub enum AddPlayerError {
    #[error(transparent)]
    Season(#[from] DomainError),
    #[error("Player `{0}` already exists")]
    PlayerExists(String),
    #[error(transparent)]
    History(#[from] HistoryError),
}

pub fn run(args: &AddPlayerArgs) -> Result<(), AddPlayerError> {
    let season = Season::load()?;

    let player_exists = season
        .players()
        .iter()
        .any(|player| player.name() == args.name());

    if player_exists {
        return Err(AddPlayerError::PlayerExists(args.name().to_owned()));
    }

    let event = PlayerCreated::create_event(args.name());
    event.execute(season)?;

    let mut history = History::load()?;
    history.append(event)?;
    history.save_to_file()?;

    println!("Player `{}` added to `{}`", args.name(), get_folder_name()?);
    Ok(())
}
