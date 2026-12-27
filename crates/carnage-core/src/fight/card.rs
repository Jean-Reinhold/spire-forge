//! A card in a deck and in a fight.

use serde::{Deserialize, Serialize};

use crate::content::cards::{CardDef, CardId, Cost, NEVER};
use crate::content::spices::{Spice, YEAST};

/// A card in the deck of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckCard {
    pub id: CardId,
    pub spice: Option<Spice>,
}

impl DeckCard {
    pub fn new(id: CardId) -> Self {
        Self { id, spice: None }
    }

    pub fn def(&self) -> &'static CardDef {
        self.id.def()
    }

    /// Whether the card has room for this spice, and the spice does something on it.
    pub fn takes(&self, spice: Spice) -> bool {
        self.spice.is_none() && spice.suits(self.def())
    }
}

/// A card in a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    /// No other card of the fight has this number.
    pub uid: u32,
    pub id: CardId,
    pub spice: Option<Spice>,
    /// What Yeast added in this fight.
    pub grown: i32,
    /// Costs nothing the next time.
    pub free: bool,
}

impl Card {
    pub fn new(uid: u32, id: CardId, spice: Option<Spice>) -> Self {
        Self { uid, id, spice, grown: 0, free: spice == Some(Spice::Vinegar) }
    }

    pub fn def(&self) -> &'static CardDef {
        self.id.def()
    }

    pub fn has(&self, spice: Spice) -> bool {
        self.spice == Some(spice)
    }

    /// What the card says with its spice. Nothing for cards that cannot be played.
    pub fn printed_cost(&self) -> Option<i32> {
        match self.def().cost {
            Cost::Heat(cost) => Some((cost - i32::from(self.has(Spice::Sugar))).max(0)),
            Cost::None => None,
        }
    }

    /// A damage, food or Block number of the card with its spice.
    pub fn sizes(&self, value: i32) -> i32 {
        self.spice.map_or(value, |spice| spice.sizes(value)) + self.grown
    }

    /// The card was used once more, and Yeast makes it bigger.
    pub(super) fn was_used(&mut self) {
        if self.has(Spice::Yeast) {
            self.grown += YEAST;
        }
    }

    /// Turns on the stove until the dish is done, and until it burns.
    pub fn turns(&self) -> Option<(u8, u8)> {
        let dish = self.def().dish.as_ref()?;
        Some(if self.has(Spice::Thyme) {
            (dish.ready.saturating_sub(1).max(1), NEVER)
        } else {
            (dish.ready, dish.burns)
        })
    }
}
