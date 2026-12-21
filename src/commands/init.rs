use crate::cli::InitArgs;
use crate::domain::Season;
use crate::history::{History, HistoryError};
use crate::{HISTORY_JSON, SEASON_JSON};
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum InitError {
    #[error("File `{0}` already exists")]
    AlreadyExists(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    History(#[from] HistoryError),
    #[error(transparent)]
    Serialize(#[from] serde_json::error::Error),
    #[error(transparent)]
    DateTime(#[from] chrono::format::ParseError),
}

pub fn run(args: &InitArgs) -> Result<(), InitError> {
    if Path::new(SEASON_JSON).exists() {
        return Err(InitError::AlreadyExists(SEASON_JSON.into()));
    }

    if Path::new(HISTORY_JSON).exists() {
        return Err(InitError::AlreadyExists(HISTORY_JSON.into()));
    }

    let mut season_json = File::create_new(SEASON_JSON)?;

    let season = Season::try_from(args)?;
    let json = serde_json::to_string(&season)?;
    season_json.write_all(json.as_bytes())?;

    History::init(None)?;

    println!("Season created");
    Ok(())
}
