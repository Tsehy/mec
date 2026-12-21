use crate::cli::HistoryArgs;
use crate::domain::Season;
use crate::history::event::EventAction;
use crate::history::{History, HistoryError};

pub fn run(args: &HistoryArgs) -> Result<(), HistoryError> {
    let season = Season::load_old(args.season())?;
    let mut history = History::load_old(args.season())?;
    let event = history.redo()?;
    event.execute(season)?;
    history.save_to_file()?;

    println!("Next command executed");
    Ok(())
}
