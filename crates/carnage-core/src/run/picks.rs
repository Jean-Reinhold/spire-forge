//! Choosing a card of the deck: to season it, to remove it or to copy it.

use serde::{Deserialize, Serialize};

use crate::content::cards::Kind;
use crate::content::spices::Spice;
use crate::fight::DeckCard;

use super::{News, Refusal, Run, Stage};

/// What happens to the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wish {
    Season(Spice),
    Remove,
    Copy,
}

/// Where the question comes from. It says what happens after the last card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    Lunch,
    Loot,
    Stove,
    /// Which of the spices for sale.
    ShopSpice(usize),
    ShopRemoval,
    Pantry,
    Story,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pick {
    pub wish: Wish,
    /// So many cards are still to choose.
    pub left: u8,
    pub source: Source,
}

impl Pick {
    /// Nothing has happened yet, so the cook can still think again.
    pub fn can_cancel(&self) -> bool {
        !matches!(self.source, Source::Lunch | Source::Story)
    }

    /// What the player reads above the deck.
    pub fn text(&self) -> String {
        match self.wish {
            Wish::Season(spice) => format!("Put {} on a card.", spice.name()),
            Wish::Remove if self.left > 1 => format!("Remove {} cards.", self.left),
            Wish::Remove => "Remove a card.".to_owned(),
            Wish::Copy => "Copy a card.".to_owned(),
        }
    }
}

impl Run {
    pub fn suits(&self, wish: Wish, card: &DeckCard) -> bool {
        match wish {
            Wish::Season(spice) => card.takes(spice),
            // Somebody without cards cannot do anything.
            Wish::Remove => card.def().kind == Kind::Mess || self.real_cards() > 1,
            Wish::Copy => card.def().kind != Kind::Mess,
        }
    }

    pub(super) fn ask_for_card(
        &mut self,
        wish: Wish,
        left: u8,
        source: Source,
    ) -> Result<(), Refusal> {
        if !self.deck.iter().any(|card| self.suits(wish, card)) {
            return Err(Refusal::DoesNotFit);
        }
        self.pick = Some(Pick { wish, left, source });
        Ok(())
    }

    /// For gifts and stories: a deck where nothing fits is not asked.
    pub(super) fn ask_if_possible(&mut self, wish: Wish, left: u8, source: Source) {
        let _ = self.ask_for_card(wish, left, source);
    }

    pub(super) fn cancel_pick(&mut self) -> Result<(), Refusal> {
        if self.pick.is_some_and(|pick| pick.can_cancel()) {
            self.pick = None;
            Ok(())
        } else {
            Err(Refusal::NotNow)
        }
    }

    pub(super) fn pick_card(&mut self, place: usize) -> Result<(), Refusal> {
        let pick = self.pick.ok_or(Refusal::NotNow)?;
        let card = *self.deck.get(place).ok_or(Refusal::NoSuchThing)?;
        if !self.suits(pick.wish, &card) {
            return Err(Refusal::DoesNotFit);
        }
        match pick.wish {
            Wish::Season(spice) => {
                self.deck[place].spice = Some(spice);
                self.news.push(News::Seasoned(self.deck[place]));
            }
            Wish::Remove => {
                self.deck.remove(place);
                self.news.push(News::Removed(card));
            }
            Wish::Copy => self.get_card(card),
        }
        self.pick = None;
        if pick.left > 1 {
            self.ask_if_possible(pick.wish, pick.left - 1, pick.source);
        }
        if self.pick.is_none() {
            self.after_pick(pick.source);
        }
        Ok(())
    }

    fn after_pick(&mut self, source: Source) {
        match (source, &mut self.stage) {
            (Source::Lunch, _) => self.deal(),
            (Source::Loot, Stage::Loot(loot)) => loot.spice = None,
            (Source::Stove, _) => self.stove_is_used(),
            (Source::ShopSpice(place), _) => self.spice_is_sold(place),
            (Source::ShopRemoval, _) => self.removal_is_sold(),
            (Source::Pantry, _) => self.next_hour(),
            (Source::Story | Source::Loot, _) => {}
        }
    }
}
