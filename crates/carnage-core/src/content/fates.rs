//! What can happen to a run outside of a fight, and the lunch box of the Mother.

use serde::{Deserialize, Serialize};

use super::cards::{CardId, Rarity};
use super::tools::Tier;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// Below zero, the cook loses coins, but never more than there are.
    Coins(i32),
    /// Percent of the maximum health.
    Heal(i32),
    /// This never takes the last health.
    Hurt(i32),
    MaxHealth(i32),
    /// A random tool of this tier.
    Tool(Tier),
    /// Random sauces. One that does not fit into the apron becomes coins.
    Sauces(usize),
    Card(CardId),
    /// A random card for this cook.
    RandomCard(Rarity),
    /// So many random cards of the deck get a random spice.
    Shake(usize),
    /// Somebody on this floor wants to talk.
    Fight,

    // The player chooses a card for these, so they come last.
    /// A random spice for one card.
    Spice,
    Remove(u8),
    Copy,
}

impl Fate {
    pub fn text(self) -> String {
        match self {
            Self::Coins(count) if count < 0 => format!("Lose {} coins.", -count),
            Self::Coins(count) => format!("Get {count} coins."),
            Self::Heal(percent) => format!("Heal {percent}% of your health."),
            Self::Hurt(health) => format!("Lose {health} health."),
            Self::MaxHealth(health) => format!("Your maximum health goes up by {health}."),
            Self::Tool(Tier::Common) => "Get a common tool.".to_owned(),
            Self::Tool(Tier::Uncommon) => "Get an uncommon tool.".to_owned(),
            Self::Tool(_) => "Get a rare tool.".to_owned(),
            Self::Sauces(1) => "Get a sauce.".to_owned(),
            Self::Sauces(count) => format!("Get {count} sauces."),
            Self::Card(id) => format!("Get the card {}.", id.def().name),
            Self::RandomCard(Rarity::Rare) => "Get a random rare card.".to_owned(),
            Self::RandomCard(Rarity::Uncommon) => "Get a random uncommon card.".to_owned(),
            Self::RandomCard(_) => "Get a random card.".to_owned(),
            Self::Shake(1) => "A random card gets a random spice.".to_owned(),
            Self::Shake(count) => format!("{count} random cards get a random spice."),
            Self::Fight => "Fight.".to_owned(),
            Self::Spice => "Put a random spice on a card.".to_owned(),
            Self::Remove(1) => "Remove a card from your deck.".to_owned(),
            Self::Remove(count) => format!("Remove {count} cards from your deck."),
            Self::Copy => "Copy a card of your deck.".to_owned(),
        }
    }
}

/// Something from the lunch box of the Mother.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Gift {
    Loaf,
    SecondBreakfast,
    PinchOfSomething,
    LittlePackets,
    HandMeDown,
    CleanApron,
    Envelope,
    RecipeCard,
    GoodSpoon,
}

pub struct GiftDef {
    pub name: &'static str,
    pub line: &'static str,
    pub does: &'static [Fate],
}

impl Gift {
    pub const ALL: [Self; 9] = [
        Self::Loaf,
        Self::SecondBreakfast,
        Self::PinchOfSomething,
        Self::LittlePackets,
        Self::HandMeDown,
        Self::CleanApron,
        Self::Envelope,
        Self::RecipeCard,
        Self::GoodSpoon,
    ];

    pub fn def(self) -> GiftDef {
        let (name, line, does): (_, _, &'static [Fate]) = match self {
            Self::Loaf => (
                "A Loaf",
                "Still warm. She made it from a part of herself.",
                &[Fate::Card(CardId::MothersBread)],
            ),
            Self::SecondBreakfast => (
                "A Second Breakfast",
                "You said that you already had one. She did not listen.",
                &[Fate::MaxHealth(8)],
            ),
            Self::PinchOfSomething => {
                ("A Pinch of Something", "In a folded napkin. Do not sneeze.", &[Fate::Spice])
            }
            Self::LittlePackets => (
                "Little Packets",
                "From all the places where she was never a guest.",
                &[Fate::Sauces(2)],
            ),
            Self::HandMeDown => (
                "A Hand-Me-Down",
                "It belonged to somebody who came back. Mostly.",
                &[Fate::Tool(Tier::Common)],
            ),
            Self::CleanApron => {
                ("A Clean Apron", "And now take out what you do not need.", &[Fate::Remove(1)])
            }
            Self::Envelope => {
                ("An Envelope", "For emergencies, and for the mouse.", &[Fate::Coins(90)])
            }
            Self::RecipeCard => (
                "A Recipe Card",
                "Her handwriting is hard to read. She has no hands.",
                &[Fate::RandomCard(Rarity::Uncommon)],
            ),
            Self::GoodSpoon => (
                "The Good Spoon",
                "She counted them. She wants it back.",
                &[Fate::Card(CardId::SilverSpoon)],
            ),
        };
        GiftDef { name, line, does }
    }
}
