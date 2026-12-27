//! The plates of Olli. A high pile is worth a lot, until it falls.

use std::iter::repeat_n;

use crate::content::status::Status as S;

use super::{Event, Fight, PILE, Step, Who};

/// Block for each plate that the Rinse Cycle washes.
pub(super) const RINSE: i32 = 4;

impl Fight {
    /// At so many plates, the pile falls.
    pub fn pile_limit(&self) -> i32 {
        PILE + self.body.amount(S::DishRack)
    }

    pub(super) fn get_plates(&mut self, count: i32) {
        if count <= 0 {
            return;
        }
        self.plates += count;
        self.tell(Event::Plates(count));
        if self.plates >= self.pile_limit() {
            self.first([Step::PileFalls]);
        }
        let clatter = self.body.amount(S::Clatter);
        if clatter > 0 {
            self.first(repeat_n(Step::SplashRandom(clatter), count as usize));
        }
    }

    /// Takes up to so many plates from the pile, and says how many there were.
    pub(super) fn take_plates(&mut self, most: i32) -> i32 {
        let count = self.plates.min(most).max(0);
        if count > 0 {
            self.plates -= count;
            self.tell(Event::Plates(-count));
        }
        count
    }

    /// The pile falls on everybody and deals 1 damage for each plate.
    pub(super) fn pile_falls(&mut self) {
        let damage = self.take_plates(self.plates);
        self.tell(Event::PileFell);
        let mut whom: Vec<Who> = self.present().map(Who::Guest).collect();
        if !self.body.has(S::Unbreakable) {
            whom.push(Who::Cook);
        }
        self.first(whom.into_iter().map(|who| Step::Splash(who, damage)));
    }
}
