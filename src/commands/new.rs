use crate::cli::{InitArgs, NewArgs};
use crate::commands::init::InitError;
use crate::domain::Season;
use crate::history::History;
use crate::{HISTORY_JSON, SEASON_JSON};
use std::io::Write;
use std::path::Path;

pub fn run(args: &NewArgs) -> Result<(), InitError> {
    if Path::new(args.name()).exists() {
        return Err(InitError::AlreadyExists(args.name().into()));
    }

    let season_json_path = format!("{}/{}", args.name(), SEASON_JSON);
    if Path::new(&season_json_path).exists() {
        return Err(InitError::AlreadyExists(SEASON_JSON.into()));
    }

    let history_json_path = format!("{}/{}", args.name(), HISTORY_JSON);
    if Path::new(&history_json_path).exists() {
        return Err(InitError::AlreadyExists(HISTORY_JSON.into()));
    }

    std::fs::create_dir(args.name())?;

    History::init(Some(args.name()))?;

    let mut season_json = std::fs::File::create_new(season_json_path)?;
    let args: InitArgs = args.into();
    let season = Season::try_from(&args)?;
    let json = serde_json::to_string(&season)?;
    season_json.write_all(json.as_bytes())?;

    println!("Season created");
    Ok(())
}
