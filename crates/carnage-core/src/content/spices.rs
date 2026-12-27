//! Spices. A card has room for one, and it stays on the card for the rest of the run.

use serde::{Deserialize, Serialize};

use super::cards::{CardDef, Cost, Kind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Spice {
    Salt,
    Sugar,
    Chili,
    Butter,
    Cinnamon,
    Garlic,
    Yeast,
    Vinegar,
    Thyme,
}

/// Burning from Chili.
pub const CHILI: i32 = 3;
/// Block from Butter.
pub const BUTTER: i32 = 3;
/// How much a card with Yeast grows with every use.
pub const YEAST: i32 = 2;

impl Spice {
    pub const ALL: [Self; 9] = [
        Self::Salt,
        Self::Sugar,
        Self::Chili,
        Self::Butter,
        Self::Cinnamon,
        Self::Garlic,
        Self::Yeast,
        Self::Vinegar,
        Self::Thyme,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Salt => "Salt",
            Self::Sugar => "Sugar",
            Self::Chili => "Chili",
            Self::Butter => "Butter",
            Self::Cinnamon => "Cinnamon",
            Self::Garlic => "Garlic",
            Self::Yeast => "Yeast",
            Self::Vinegar => "Vinegar",
            Self::Thyme => "Thyme",
        }
    }

    /// What it does on a card.
    pub fn text(self) -> &'static str {
        match self {
            Self::Salt => "Damage, food and Block are 40% higher.",
            Self::Sugar => "Costs 1 Heat less.",
            Self::Chili => "Also gives a guest 3 Burning.",
            Self::Butter => "Also gives you 3 Block.",
            Self::Cinnamon => "Also draws a card.",
            Self::Garlic => "Also gives a guest 1 Limp.",
            Self::Yeast => "Damage, food and Block grow by 2 with every use in a fight.",
            Self::Vinegar => "Is in your first hand of every fight, and is free the first time.",
            Self::Thyme => "Never burns, and is done one turn earlier if that is possible.",
        }
    }

    /// Whether the spice does anything on this card.
    pub fn suits(self, def: &CardDef) -> bool {
        if def.kind == Kind::Mess {
            return false;
        }
        match self {
            Self::Salt | Self::Yeast => def.has_size(),
            Self::Sugar => matches!(def.cost, Cost::Heat(1..)),
            Self::Thyme => def.dish.is_some(),
            Self::Chili | Self::Butter | Self::Cinnamon | Self::Garlic | Self::Vinegar => true,
        }
    }

    /// A number of a card with this spice.
    pub fn sizes(self, value: i32) -> i32 {
        match self {
            // Rounded up, so that it always does something.
            Self::Salt => value + (value * 2 + 4) / 5,
            _ => value,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salt_adds_forty_percent_and_at_least_one() {
        assert_eq!([1, 2, 5, 7, 10, 32].map(|n| Spice::Salt.sizes(n)), [2, 3, 7, 10, 14, 45]);
    }

    #[test]
    fn every_card_that_is_no_mess_can_take_most_spices() {
        for id in crate::content::cards::CardId::all() {
            let def = id.def();
            let suits = Spice::ALL.iter().filter(|spice| spice.suits(def)).count();
            assert!(suits >= 5 || def.kind == Kind::Mess, "{} takes only {suits}", def.name);
        }
    }
}
