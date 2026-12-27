//! The four floors, and who sits together on each of them.

use serde::{Deserialize, Serialize};

use super::GuestId::{self as G, *};

/// Guests that share a table.
pub type Group = &'static [G];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Floor {
    Cellar,
    Kitchen,
    Hall,
    Hearth,
}

impl Floor {
    pub const ALL: [Self; 4] = [Self::Cellar, Self::Kitchen, Self::Hall, Self::Hearth];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cellar => "The Cellar",
            Self::Kitchen => "The Kitchen",
            Self::Hall => "The Dining Hall",
            Self::Hearth => "The Hearth",
        }
    }

    /// One line for the moment when a cook comes in.
    pub fn line(self) -> &'static str {
        match self {
            Self::Cellar => "Damp, dark, and something drips.",
            Self::Kitchen => "Hot, loud, and everything has a handle.",
            Self::Hall => "Candles, silver, and a very long table.",
            Self::Hearth => "One room. It has been waiting for you.",
        }
    }

    pub fn next(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }

    /// Groups for the first hours of the floor.
    pub fn light(self) -> &'static [Group] {
        match self {
            Self::Cellar => &[
                &[Aspic],
                &[Dill, Will],
                &[OldPotato],
                &[Shrimp, Shrimp, Shrimp],
                &[CellarMouse, CellarMouse],
            ],
            Self::Kitchen => {
                &[&[Lobster], &[Spaghetti], &[HotPan], &[Dumpling, Dumpling], &[Whisk, Ladle]]
            }
            Self::Hall => &[&[Souffle], &[Custard], &[Fondue], &[Fork, Knife], &[Oyster, Spoon]],
            Self::Hearth => &[],
        }
    }

    /// Groups for the later hours.
    pub fn heavy(self) -> &'static [Group] {
        match self {
            Self::Cellar => &[
                &[Onion, CellarMouse],
                &[OldCheese, Shrimp, Shrimp],
                &[Cork, Aspic],
                &[OldPotato, Shrimp],
                &[Dill, Will, CellarMouse],
                &[OldCheese, Cork],
            ],
            Self::Kitchen => &[
                &[Blender, RawEgg],
                &[Inspector, HotPan],
                &[Lobster, Ladle],
                &[Spaghetti, RawEgg],
                &[Dumpling, Dumpling, Dumpling],
                &[Whisk, Ladle, RawEgg],
            ],
            Self::Hall => &[
                &[Souffle, Champagne],
                &[Waiter, Custard],
                &[Fork, Knife, Spoon],
                &[Oyster, Champagne],
                &[Waiter, Spoon],
                &[Fondue, Fork],
            ],
            Self::Hearth => &[],
        }
    }

    /// The big appetites of the floor.
    pub fn big(self) -> &'static [Group] {
        match self {
            Self::Cellar => &[&[Mousetrap], &[RunawayDough]],
            Self::Kitchen => &[&[KnifeBlock], &[GreaseFire]],
            Self::Hall => &[&[Candelabra], &[DessertTrolley]],
            Self::Hearth => &[],
        }
    }

    /// Who may wait at dinner.
    pub fn bosses(self) -> &'static [G] {
        match self {
            Self::Cellar => &[Stockpot, Barrel],
            Self::Kitchen => &[Freezer, EspressoMachine],
            Self::Hall => &[Critic, WeddingCake],
            Self::Hearth => &[Hearth],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Rank;
    use super::*;

    #[test]
    fn everybody_can_be_met_and_sits_with_the_right_people() {
        let mut met: Vec<G> = vec![Profiterole];
        for floor in Floor::ALL {
            for group in floor.light().iter().chain(floor.heavy()) {
                assert!(group.iter().all(|guest| guest.def().rank == Rank::Normal));
                met.extend(*group);
            }
            for group in floor.big() {
                assert!(group.iter().all(|guest| guest.def().rank == Rank::Big));
                met.extend(*group);
            }
            assert!(floor.bosses().iter().all(|guest| guest.def().rank == Rank::Boss));
            met.extend(floor.bosses());
        }
        for guest in G::all() {
            assert!(met.contains(&guest), "nobody meets {guest:?}");
        }
    }
}
