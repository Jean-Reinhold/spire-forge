//! The Cellar: damp, dark, and something drips.

use super::Deed::{Block, BlockAll, Gain, Give, Hit, HitPer, Lose, Mess, Steal};
use super::GuestId as G;
use super::Mind::Cycle;
use super::{GuestDef, does, guest};
use crate::content::cards::{CardId, Pile};
use crate::content::status::Status as S;

pub static GUESTS: &[GuestDef] = &[
    guest(
        G::Aspic,
        "Aspic",
        "The carrot inside has been watching you for a while.",
        (34, 38),
        22,
        Cycle(&[0, 1, 2]),
        &[
            does("Wobble", &[Hit(7, 1)]),
            does("Quiver", &[Hit(4, 1), Block(7)]),
            does("Carrot first", &[Hit(11, 1)]),
        ],
    )
    .with(&[(S::Wobbles, 8)]),
    guest(
        G::Dill,
        "Dill",
        "They were never more than a finger apart.",
        (19, 22),
        13,
        Cycle(&[0, 1]),
        &[does("Crunch", &[Hit(6, 1)]), does("Brine", &[Hit(3, 1), Give(S::Salted, 2)])],
    )
    .with(&[(S::Twins, 3)]),
    guest(
        G::Will,
        "Will",
        "Will is the shorter one. Do not say so.",
        (19, 22),
        13,
        Cycle(&[1, 0]),
        &[does("Crunch", &[Hit(6, 1)]), does("Close the jar", &[BlockAll(5)])],
    )
    .with(&[(S::Twins, 3)]),
    guest(
        G::OldPotato,
        "Old Potato",
        "It has many eyes, and all of them are open.",
        (40, 44),
        24,
        Cycle(&[0, 1, 2]),
        &[
            does("Roll", &[Hit(7, 1)]),
            does("Stare", &[Block(6), Give(S::Limp, 1)]),
            does("Roll back", &[Hit(4, 2)]),
        ],
    )
    .with(&[(S::ManyEyes, 4)]),
    guest(
        G::CellarMouse,
        "Cellar Mouse",
        "Leaves a small thank-you note.",
        (16, 19),
        11,
        Cycle(&[0, 1, 2]),
        &[
            does("Nibble", &[Hit(3, 2)]),
            does("Help itself", &[Steal]),
            does("Pardon me", &[Hit(6, 1)]),
        ],
    ),
    guest(
        G::OldCheese,
        "Old Cheese",
        "You noticed it before you saw it.",
        (30, 34),
        20,
        Cycle(&[0, 1, 2]),
        &[
            does("Air out", &[Mess(CardId::Stink, 2, Pile::Discard)]),
            does("Roll", &[Hit(9, 1)]),
            does("Blue side up", &[Hit(6, 1), Give(S::Limp, 1)]),
        ],
    ),
    guest(
        G::Shrimp,
        "Shrimp",
        "There were more of them once. It was a cocktail.",
        (10, 13),
        8,
        Cycle(&[0, 2, 1]),
        &[does("Pinch", &[Hit(4, 1)]), does("Curl up", &[Block(5)]), does("Flick", &[Hit(2, 2)])],
    ),
    guest(
        G::Onion,
        "Onion",
        "It says that it is not personal.",
        (27, 31),
        20,
        Cycle(&[0, 1, 2]),
        &[
            does("Sting", &[Hit(8, 1)]),
            does("Another layer", &[Block(10)]),
            does("Roll", &[Hit(5, 1), Block(5)]),
        ],
    )
    .behind(8)
    .with(&[(S::Tears, 2)]),
    guest(
        G::Cork,
        "Cork",
        "Shaken, a long time ago.",
        (26, 30),
        0,
        Cycle(&[0, 1, 2]),
        &[
            does("Fizz", &[Block(6)]),
            does("Hiss", &[Block(6), Give(S::Salted, 1)]),
            does("Pop", &[Hit(17, 1)]),
        ],
    ),
    // Big appetites
    guest(
        G::Mousetrap,
        "The Mousetrap",
        "For once, the cheese is real.",
        (52, 56),
        0,
        Cycle(&[0, 2, 1]),
        &[
            does("Set the spring", &[Gain(S::IsSet, 12), Block(8)]),
            does("Bait", &[Hit(7, 1), Give(S::Limp, 1)]),
            does("Snap shut", &[Hit(17, 1)]),
        ],
    )
    .big(),
    guest(
        G::RunawayDough,
        "Runaway Dough",
        "Somebody said: just leave it for an hour.",
        (46, 50),
        44,
        Cycle(&[0, 1, 2]),
        &[
            does("Spread", &[Hit(9, 1)]),
            does("Stick", &[Hit(5, 1), Give(S::Tangled, 2)]),
            does("Fold over", &[Hit(14, 1)]),
        ],
    )
    .big()
    .with(&[(S::Rises, 6)]),
    // At dinner
    guest(
        G::Stockpot,
        "The Stockpot",
        "Everything goes in. That is the whole recipe.",
        (128, 128),
        0,
        Cycle(&[0, 1, 0, 2]),
        &[
            does("Into the pot", &[Hit(7, 1), Gain(S::Collects, 2)]),
            does("Stir", &[Block(10), Give(S::Limp, 1), Gain(S::Collects, 1)]),
            does("Boil over", &[HitPer(5, S::Collects), Lose(S::Collects)]),
        ],
    )
    .boss()
    .with(&[(S::Collects, 1)]),
    guest(
        G::Barrel,
        "The Barrel",
        "A hundred years old, and it does not like to be told.",
        (120, 120),
        96,
        Cycle(&[0, 1, 2, 3]),
        &[
            does("Drip", &[Hit(8, 1)]),
            does("Slosh", &[Hit(4, 2)]),
            does("Creak", &[Block(12), Give(S::Salted, 2)]),
            does("Pull the bung", &[Hit(14, 1)]),
        ],
    )
    .boss()
    .with(&[(S::Ferments, 3)]),
];
