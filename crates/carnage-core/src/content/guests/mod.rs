//! The guests of the house as tables.
//!
//! A guest has a list of moves and a mind that chooses from it. A move is made of deeds. The
//! fight carries them out, and the signs over the head of a guest show the same deeds.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use super::cards::{CardId, Pile};
use super::status::Status;

mod cellar;
mod groups;
mod hall;
mod hearth;
mod kitchen;

pub use groups::{Floor, Group};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum GuestId {
    // The Cellar
    Aspic,
    Dill,
    Will,
    OldPotato,
    CellarMouse,
    OldCheese,
    Shrimp,
    Onion,
    Cork,
    Mousetrap,
    RunawayDough,
    Stockpot,
    Barrel,

    // The Kitchen
    Lobster,
    Spaghetti,
    HotPan,
    Whisk,
    Ladle,
    Blender,
    Dumpling,
    Inspector,
    RawEgg,
    KnifeBlock,
    GreaseFire,
    Freezer,
    EspressoMachine,

    // The Dining Hall
    Souffle,
    Custard,
    Champagne,
    Fork,
    Knife,
    Spoon,
    Oyster,
    Fondue,
    Waiter,
    Candelabra,
    DessertTrolley,
    Profiterole,
    Critic,
    WeddingCake,

    // The Hearth
    Hearth,
}

/// One thing that a guest does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    /// Damage, and how often.
    Hit(i32, i32),
    /// Damage, once for each of a status on the guest.
    HitPer(i32, Status),
    Block(i32),
    BlockAll(i32),
    HealAll(i32),
    Gain(Status, i32),
    GainAll(Status, i32),
    /// All of a status goes away.
    Lose(Status),
    /// To the cook.
    Give(Status, i32),
    Mess(CardId, i32, Pile),
    /// Takes the first dish from the stove and eats it.
    Steal,
    /// Takes every raw dish from the stove.
    ClearRaw,
    /// So many burners are cold for so many turns.
    Chill(i32, u8),
    /// So many cards from the top of the draw pile are used up.
    Pull(i32),
    /// One of these sits down.
    Bring(&'static [GuestId]),
}

impl Deed {
    pub fn is_hit(&self) -> bool {
        matches!(self, Self::Hit(..) | Self::HitPer(..))
    }
}

pub struct Move {
    pub name: &'static str,
    pub does: &'static [Deed],
}

/// How a guest chooses. The numbers are places in its list of moves.
#[derive(Clone, Copy)]
pub enum Mind {
    /// One after the other, and then from the start again.
    Cycle(&'static [u8]),
    /// By chance, but never the same move twice in a row. The second number is the weight.
    Mixed(&'static [(u8, u32)]),
    /// A cycle for every tier, from the bottom to the top.
    Tiers(&'static [&'static [u8]]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Rank {
    Normal,
    /// A big appetite.
    Big,
    Boss,
}

pub struct GuestDef {
    pub id: GuestId,
    pub name: &'static str,
    /// One dry line about the guest.
    pub line: &'static str,
    pub rank: Rank,
    /// From the least to the most.
    pub health: (i32, i32),
    /// Nothing for pots, knives and machines. They do not eat.
    pub hunger: i32,
    pub block: i32,
    pub traits: &'static [(Status, i32)],
    pub mind: Mind,
    pub moves: &'static [Move],
}

const fn guest(
    id: GuestId,
    name: &'static str,
    line: &'static str,
    health: (i32, i32),
    hunger: i32,
    mind: Mind,
    moves: &'static [Move],
) -> GuestDef {
    GuestDef {
        id,
        name,
        line,
        rank: Rank::Normal,
        health,
        hunger,
        block: 0,
        traits: &[],
        mind,
        moves,
    }
}

const fn does(name: &'static str, does: &'static [Deed]) -> Move {
    Move { name, does }
}

impl GuestDef {
    const fn with(mut self, traits: &'static [(Status, i32)]) -> Self {
        self.traits = traits;
        self
    }

    /// It sits down with so much Block.
    const fn behind(mut self, block: i32) -> Self {
        self.block = block;
        self
    }

    const fn big(mut self) -> Self {
        self.rank = Rank::Big;
        self
    }

    const fn boss(mut self) -> Self {
        self.rank = Rank::Boss;
        self
    }
}

/// All guests, in the order of [`GuestId`].
static ALL: LazyLock<Vec<&'static GuestDef>> = LazyLock::new(|| {
    let floors = [cellar::GUESTS, kitchen::GUESTS, hall::GUESTS, hearth::GUESTS];
    let mut all: Vec<&'static GuestDef> = floors.into_iter().flatten().collect();
    all.sort_by_key(|def| def.id);
    all
});

impl GuestId {
    pub fn all() -> impl Iterator<Item = Self> {
        ALL.iter().map(|def| def.id)
    }

    pub fn def(self) -> &'static GuestDef {
        let def = ALL[self as usize];
        debug_assert_eq!(def.id, self, "every guest has one entry in a table");
        def
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_guest_has_exactly_one_entry() {
        for (place, id) in GuestId::all().enumerate() {
            assert_eq!(id as usize, place, "{id:?} is missing or twice in the tables");
        }
        assert_eq!(GuestId::all().last(), Some(GuestId::Hearth));
    }

    #[test]
    fn every_mind_uses_all_moves_of_its_guest() {
        for def in ALL.iter() {
            let mut used: Vec<usize> = match def.mind {
                Mind::Cycle(moves) => moves.iter().map(|place| usize::from(*place)).collect(),
                Mind::Mixed(moves) => moves.iter().map(|(place, _)| usize::from(*place)).collect(),
                Mind::Tiers(tiers) => {
                    tiers.iter().copied().flatten().map(|place| usize::from(*place)).collect()
                }
            };
            used.sort_unstable();
            used.dedup();
            assert_eq!(used, (0..def.moves.len()).collect::<Vec<_>>(), "{}", def.name);
        }
    }

    #[test]
    fn a_boss_that_eats_cannot_get_full_from_one_cook() {
        let most = super::super::cooks::CookId::ALL.map(|cook| cook.def().health).into_iter().max();
        for def in ALL.iter().filter(|def| def.rank == Rank::Boss && def.hunger > 0) {
            assert!(Some(def.hunger) > most, "{} is full after one cook", def.name);
        }
    }
}
