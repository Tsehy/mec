use crate::cli::HistoryArgs;
use crate::history::{History, HistoryError};
use std::cmp::Ordering;

pub fn run(args: &HistoryArgs) -> Result<(), HistoryError> {
    let history = History::load()?;

    let state = history.state();
    let event_len = history.events().len();
    let events = history
        .events()
        .iter()
        .enumerate()
        .filter(|e| args.all() || e.0 <= state)
        .rev();

    for (idx, event) in events.take(args.count().unwrap_or(event_len)) {
        let prefix = match idx.cmp(&state) {
            Ordering::Less => '|',
            Ordering::Equal => '>',
            Ordering::Greater => ' ',
        };
        println!("{} {}", prefix, event);
    }

    Ok(())
}
