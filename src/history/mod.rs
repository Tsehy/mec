use serde::{Deserialize, Serialize};

use crate::HISTORY_JSON;
use crate::history::event::Event;
use std::io::Write;
use std::str::FromStr;

pub mod event;
pub mod game_created;
pub mod player_created;

#[derive(Debug, thiserror::Error)]
pub enum HistoryError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    IntParse(#[from] std::num::ParseIntError),
    #[error(transparent)]
    Domain(#[from] crate::domain::DomainError),
    #[error(transparent)]
    Serde(#[from] serde_json::Error),
    #[error("No event to undo")]
    EmptyHistory,
    #[error("Cannot undo `Init` event")]
    UndoInit,
    #[error("No event to redo")]
    EmptyFuture,
    #[error("History is corrupted: {0}")]
    CorruptedHistory(String),
}

#[derive(Serialize, Deserialize)]
pub struct History {
    state: usize,
    events: Vec<String>,
}

impl History {
    pub fn init() -> Result<(), HistoryError> {
        let history = History {
            state: 0,
            events: ["Init".into()].into(),
        };
        let history_json = serde_json::to_string(&history)?;
        std::fs::File::create_new(HISTORY_JSON)?.write_all(history_json.as_bytes())?;
        Ok(())
    }

    pub fn load_old(season_name: &str) -> Result<Self, HistoryError> {
        let state: usize = std::fs::read_to_string(format!(".mec/{season_name}/state"))?.parse()?;
        let events: Vec<String> = std::fs::read_to_string(format!(".mec/{season_name}/history"))?
            .lines()
            .map(ToOwned::to_owned)
            .collect();

        Ok(History { events, state })
    }

    pub fn load() -> Result<Self, HistoryError> {
        let json = std::fs::read_to_string(HISTORY_JSON)?;
        let history: History = serde_json::from_str(&json)?;
        Ok(history)
    }

    pub fn append(&mut self, event: Event) -> Result<(), HistoryError> {
        if self.events.len() <= self.state {
            return Err(HistoryError::CorruptedHistory(
                "State pointer is outside of history".to_owned(),
            ));
        }
        self.events = self.events[..=self.state].to_vec();

        self.events.push(event.to_string());
        self.state += 1;

        Ok(())
    }

    pub fn undo(&mut self) -> Result<Event, HistoryError> {
        match self.events.get(self.state) {
            None => Err(HistoryError::EmptyHistory),
            Some(history_entry) => {
                if history_entry == "Init" {
                    return Err(HistoryError::UndoInit);
                }

                self.state -= 1;
                Event::from_str(history_entry).map_err(|_| {
                    HistoryError::CorruptedHistory(format!("Cannot parse `{history_entry}` event"))
                })
            }
        }
    }

    pub fn redo(&mut self) -> Result<Event, HistoryError> {
        match self.events.get(self.state + 1) {
            None => Err(HistoryError::EmptyFuture),
            Some(history_entry) => {
                self.state += 1;
                Event::from_str(history_entry).map_err(|_| {
                    HistoryError::CorruptedHistory(format!("Cannot parse `{history_entry}` event"))
                })
            }
        }
    }

    pub fn save_to_file(self) -> Result<(), HistoryError> {
        let json = serde_json::to_string(&self)?;
        std::fs::write(HISTORY_JSON, json.as_bytes())?;
        Ok(())
    }
}
