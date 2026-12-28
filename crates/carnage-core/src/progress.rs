//! What stays when a run is over: unlocked cooks and stars, everybody who was met, and the
//! best nights.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::content::cards::CardId;
use crate::content::cooks::CookId;
use crate::content::guests::{Floor, GuestId, Rank};
use crate::content::stars::MOST_STARS;
use crate::content::tools::ToolId;
use crate::fight::Exit;
use crate::run::{Run, Stage, Tally};

/// So many nights are in the book.
const NIGHTS: usize = 12;

/// Something that the Mother explains once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Hint {
    Play,
    Signs,
    Stove,
    Serve,
    Fire,
    Hand,
    Hunger,
    Humble,
    Doors,
    Spice,
    Edge,
    Finds,
    Cake,
    Plates,
}

/// One finished run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Night {
    pub cook: CookId,
    pub stars: u8,
    pub floor: Floor,
    pub hour: u8,
    pub won: Option<Exit>,
    /// Who beat the cook.
    pub guests: Vec<GuestId>,
    pub cards: usize,
    pub tools: Vec<ToolId>,
    pub tally: Tally,
    /// The day of a dish of the day, counted from 1970.
    pub day: Option<u32>,
}

impl Night {
    /// How far somebody came. More is better.
    pub fn reach(&self) -> u32 {
        let won = if self.won.is_some() { 100 } else { 0 };
        won + u32::from(self.stars) * u32::from(self.won.is_some()) * 10
            + self.floor as u32 * 10
            + u32::from(self.hour)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub runs: u32,
    pub wins: u32,
    /// Stars that every cook can choose, in the order of [`CookId`].
    stars: [u8; 4],
    /// The farthest floor of any run.
    deepest: u8,
    /// Somebody put the fire out, and somebody fed it.
    pub put_out: bool,
    pub fed: bool,
    pub met: BTreeSet<GuestId>,
    pub cards: BTreeSet<CardId>,
    pub tools: BTreeSet<ToolId>,
    /// What the Mother has explained.
    pub hints: BTreeSet<Hint>,
    /// The best nights first.
    pub nights: Vec<Night>,
    /// The last dish of the day.
    pub day: Option<Night>,
}

impl Progress {
    /// What a player has to do for a cook, or nothing when the cook is ready.
    pub fn is_locked(&self, cook: CookId) -> Option<&'static str> {
        let (open, how) = match cook {
            CookId::Berta => (true, ""),
            CookId::Moss => (self.runs >= 1, "Finish one run, in any way."),
            CookId::Luc => (self.deepest >= Floor::Kitchen as u8, "Reach the Kitchen."),
            CookId::Olli => (self.deepest >= Floor::Hall as u8, "Reach the Dining Hall."),
        };
        (!open).then_some(how)
    }

    /// The most stars that a cook can take on.
    pub fn stars(&self, cook: CookId) -> u8 {
        self.stars[cook as usize]
    }

    /// Everybody and everything that the run shows now.
    pub fn see(&mut self, run: &Run) {
        self.cards.extend(run.deck.iter().map(|card| card.id));
        self.tools.extend(&run.tools);
        match &run.stage {
            Stage::Fight(brawl) => self.met.extend(&brawl.guests),
            Stage::Loot(loot) => self.cards.extend(loot.cards.iter().map(|card| card.id)),
            Stage::Shop(shop) => {
                self.cards.extend(shop.cards.iter().map(|offer| offer.what.id));
                self.tools.extend(shop.tools.iter().map(|offer| offer.what));
            }
            _ => {}
        }
        if let Some(fight) = run.fight() {
            self.met.extend(fight.guests.iter().map(|guest| guest.id));
        }
        self.deepest = self.deepest.max(run.floor as u8);
    }

    /// Writes a finished run into the book. Says what it unlocked.
    pub fn finish(&mut self, run: &Run, day: Option<u32>) -> Vec<Unlocked> {
        let Stage::Over(end) = &run.stage else { return Vec::new() };
        let locked: Vec<CookId> =
            CookId::ALL.into_iter().filter(|cook| self.is_locked(*cook).is_some()).collect();
        self.see(run);
        self.runs += 1;
        self.put_out |= end.won == Some(Exit::Beaten);
        self.fed |= end.won == Some(Exit::Full);
        let mut new = Vec::new();
        if end.won.is_some() {
            self.wins += 1;
            let stars = &mut self.stars[run.cook as usize];
            if run.stars >= *stars && *stars < MOST_STARS {
                *stars += 1;
                new.push(Unlocked::Stars(run.cook, *stars));
            }
        }
        let open = locked.into_iter().filter(|cook| self.is_locked(*cook).is_none());
        new.extend(open.map(Unlocked::Cook));
        let night = Night {
            cook: run.cook,
            stars: run.stars,
            floor: run.floor,
            hour: run.hour,
            won: end.won,
            guests: end.guests.clone(),
            cards: run.deck.len(),
            tools: run.tools.clone(),
            tally: run.tally,
            day,
        };
        if day.is_some() {
            self.day = Some(night.clone());
        }
        let place = self.nights.partition_point(|own| own.reach() >= night.reach());
        self.nights.insert(place, night);
        self.nights.truncate(NIGHTS);
        new
    }

    /// Bosses that were met, for the first page of the book.
    pub fn bosses(&self) -> usize {
        self.met.iter().filter(|guest| guest.def().rank == Rank::Boss).count()
    }
}

/// Something new after a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unlocked {
    Cook(CookId),
    Stars(CookId, u8),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{Choice, End};

    fn over(cook: CookId, stars: u8, floor: Floor, won: Option<Exit>) -> Run {
        let mut run = Run::new(cook, stars, 1);
        run.choose(Choice::GiveUp).expect("a run can always end");
        run.floor = floor;
        run.stage = Stage::Over(End { won, guests: Vec::new() });
        run
    }

    #[test]
    fn cooks_open_one_after_the_other() {
        let mut progress = Progress::default();
        let open = |progress: &Progress| {
            CookId::ALL.into_iter().filter(|cook| progress.is_locked(*cook).is_none()).count()
        };
        assert_eq!(open(&progress), 1);
        let new = progress.finish(&over(CookId::Berta, 0, Floor::Cellar, None), None);
        assert_eq!((open(&progress), new), (2, vec![Unlocked::Cook(CookId::Moss)]));
        let new = progress.finish(&over(CookId::Moss, 0, Floor::Hall, None), None);
        assert_eq!(open(&progress), 4);
        assert_eq!(new, [Unlocked::Cook(CookId::Luc), Unlocked::Cook(CookId::Olli)]);
    }

    #[test]
    fn only_a_win_with_the_most_stars_opens_the_next_one() {
        let mut progress = Progress::default();
        let win = |stars| over(CookId::Berta, stars, Floor::Hearth, Some(Exit::Full));
        progress.finish(&win(0), None);
        progress.finish(&win(0), None);
        assert_eq!((progress.stars(CookId::Berta), progress.stars(CookId::Moss)), (1, 0));
        for stars in 1..=MOST_STARS {
            progress.finish(&win(stars), None);
        }
        assert_eq!(progress.stars(CookId::Berta), MOST_STARS);
        assert!(progress.fed && !progress.put_out);
    }

    #[test]
    fn the_best_night_is_first_and_the_book_does_not_grow_forever() {
        let mut progress = Progress::default();
        for floor in [Floor::Cellar, Floor::Hall, Floor::Kitchen] {
            progress.finish(&over(CookId::Berta, 0, floor, None), None);
        }
        assert_eq!(progress.nights[0].floor, Floor::Hall);
        for _ in 0..30 {
            progress.finish(&over(CookId::Berta, 0, Floor::Cellar, None), None);
        }
        assert_eq!(progress.nights.len(), NIGHTS);
        assert_eq!(progress.nights[0].floor, Floor::Hall);
    }
}
