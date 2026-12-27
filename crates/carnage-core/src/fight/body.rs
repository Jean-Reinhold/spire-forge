//! Health, Block and everything that sticks to somebody.

use serde::{Deserialize, Serialize};

use crate::content::status::Status;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Body {
    pub health: i32,
    pub max: i32,
    pub block: i32,
    /// In the order in which it came.
    pub stuck: Vec<(Status, i32)>,
}

impl Body {
    pub fn new(health: i32, max: i32) -> Self {
        Self { health, max, block: 0, stuck: Vec::new() }
    }

    /// The number of a status, or 0.
    pub fn amount(&self, status: Status) -> i32 {
        self.stuck.iter().find(|(own, _)| *own == status).map_or(0, |(_, amount)| *amount)
    }

    pub fn has(&self, status: Status) -> bool {
        self.amount(status) > 0
    }

    /// Adds to a status. At 0 it is gone.
    pub fn add(&mut self, status: Status, amount: i32) {
        match self.stuck.iter_mut().find(|(own, _)| *own == status) {
            Some((_, own)) => *own += amount,
            None => self.stuck.push((status, amount)),
        }
        self.stuck.retain(|(_, amount)| *amount > 0);
    }
}
