//! Finds: small free cards that Moss brings back from the forest.

use serde::{Deserialize, Serialize};

use super::CardId as C;
use super::Rarity::Special;
use super::{CardDef, Cost, Do, Kind, block, card, draw, feed, give, heat, hit, is};
use crate::content::status::Status as S;

const fn find(id: C, name: &'static str, does: &'static [Do]) -> CardDef {
    card(id, name, Kind::Find, Special, Cost::Heat(0), does)
}

pub static CARDS: &[CardDef] = &[
    find(C::Hazelnut, "Hazelnut", &[hit(6)]),
    find(C::Blackberry, "Blackberry", &[feed(4)]),
    find(C::Nettle, "Nettle", &[give(S::Burning, 4)]),
    find(C::DockLeaf, "Dock Leaf", &[block(5)]),
    find(C::RedCap, "Red Cap", &[Do::Mushroom(0)]),
    find(C::BlueFrill, "Blue Frill", &[Do::Mushroom(1)]),
    find(C::GoldBell, "Gold Bell", &[Do::Mushroom(2)]),
    find(C::BlackHorn, "Black Horn", &[Do::Mushroom(3)]),
];

impl C {
    /// What a cook can bring back from the forest.
    pub const PLAIN_FINDS: [Self; 4] =
        [Self::Hazelnut, Self::Blackberry, Self::Nettle, Self::DockLeaf];
    pub const MUSHROOMS: [Self; 4] =
        [Self::RedCap, Self::BlueFrill, Self::GoldBell, Self::BlackHorn];
}

/// What a mushroom does. Every run gives the four meanings to the four mushrooms anew.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Meaning {
    Strong,
    Clear,
    Thick,
    Bad,
}

impl Meaning {
    pub const ALL: [Self; 4] = [Self::Strong, Self::Clear, Self::Thick, Self::Bad];

    /// Who knows that a mushroom is bad gives it to somebody else.
    pub fn does(self, known: bool) -> &'static [Do] {
        const STRONG: &[Do] = &[heat(2)];
        const CLEAR: &[Do] = &[draw(2)];
        const THICK: &[Do] = &[block(9)];
        const SICK: &[Do] = &[Do::Hurt(is(3))];
        const OFFERED: &[Do] = &[hit(10)];
        match self {
            Self::Strong => STRONG,
            Self::Clear => CLEAR,
            Self::Thick => THICK,
            Self::Bad if known => OFFERED,
            Self::Bad => SICK,
        }
    }
}
