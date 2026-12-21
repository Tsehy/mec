use crate::domain::Season;
use crate::history::event::EventAction;
use crate::history::{History, HistoryError};

pub fn run() -> Result<(), HistoryError> {
    let season = Season::load()?;
    let mut history = History::load()?;
    let event = history.redo()?;
    event.execute(season)?;
    history.save_to_file()?;

    println!("Next command executed\n({})", event.to_string());
    Ok(())
}
