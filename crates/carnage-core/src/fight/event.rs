//! What happens in a fight, for picture and sound. The rules never read it.

use crate::content::cards::{CardId, Layer, Pile, State};
use crate::content::sauces::SauceId;
use crate::content::status::Status;
use crate::content::tools::ToolId;

use super::{Card, Exit};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Who {
    Cook,
    /// Its place in the row. A place is never used again.
    Guest(usize),
}

/// Where damage comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harm {
    Hit,
    /// Damage that is not a hit. Block stops it.
    Splash,
    /// Health that goes away directly.
    Loss,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    TurnBegins(u32),
    TurnEnds,
    /// A card goes somewhere. New cards come from nowhere.
    Moved {
        card: Card,
        from: Option<Pile>,
        to: Pile,
    },
    /// A card leaves the fight.
    Left(Card),
    Shuffled,
    Played {
        card: Card,
        target: Option<usize>,
    },
    Stoked(Card),
    Heat(i32),

    PutOn {
        burner: usize,
        card: Card,
    },
    /// A dish reached its next state.
    Cooked(usize, State),
    Served {
        burner: usize,
        state: State,
        target: Option<usize>,
    },
    /// Somebody took a dish from the stove.
    Taken {
        burner: usize,
        by: usize,
    },
    BurnerCold(usize),
    NewBurner,

    Struck {
        to: Who,
        harm: Harm,
        lost: i32,
        blocked: i32,
    },
    /// Nothing got through at all.
    NoEffect(Who),
    Fed(usize, i32),
    Healed(Who, i32),
    GotBlock(Who, i32),
    BlockBroke(Who),
    /// A status changes by that much.
    Status(Who, Status, i32),

    LayerOn(Layer),
    LayerServed(Layer),
    LayerFell(Layer),
    /// Plates come or go.
    Plates(i32),
    PileFell,
    Learned(CardId),

    ToolWorks(ToolId),
    SauceUsed(SauceId),
    Coins(i32),

    GuestActs(usize),
    GuestComes(usize),
    GuestLeaves(usize, Exit),
    /// A tier of the Wedding Cake fell.
    TierFalls(usize),
    CookDown,
    /// Something saved the cook.
    CookRises,
    Won,
}
