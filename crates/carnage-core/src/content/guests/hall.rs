//! The Dining Hall: candles, silver, and a very long table.

use super::Deed::{
    Block, BlockAll, Bring, ClearRaw, Gain, GainAll, Give, HealAll, Hit, HitPer, Lose, Mess, Pull,
};
use super::GuestId as G;
use super::Mind::{Cycle, Tiers};
use super::{GuestDef, does, guest};
use crate::content::cards::{CardId, Pile};
use crate::content::status::Status as S;

pub static GUESTS: &[GuestDef] = &[
    guest(
        G::Souffle,
        "Soufflé",
        "Please lower your voice.",
        (101, 110),
        53,
        Cycle(&[0, 1, 2]),
        &[
            does("Rise", &[Block(10), Gain(S::Anger, 2)]),
            does("Puff", &[Hit(20, 1)]),
            does("Lean over", &[Hit(9, 3)]),
        ],
    )
    .with(&[(S::LightAsAir, 25)]),
    guest(
        G::Custard,
        "Custard",
        "Knock first.",
        (66, 73),
        48,
        Cycle(&[0, 2, 1]),
        &[
            does("Jiggle", &[Hit(20, 1)]),
            does("Burn the sugar", &[Block(15)]),
            does("Sticky side", &[Hit(12, 1), Give(S::Tangled, 2)]),
        ],
    )
    .behind(34)
    .with(&[(S::Firm, 1)]),
    guest(
        G::Champagne,
        "Champagne",
        "It was a very good year. It does not say which one.",
        (55, 62),
        0,
        Cycle(&[0, 1, 2]),
        &[
            does("Pour for everybody", &[GainAll(S::Anger, 2)]),
            does("Cork", &[Hit(20, 1)]),
            does("Cheers", &[Hit(9, 1), HealAll(8)]),
        ],
    ),
    guest(
        G::Fork,
        "Fork",
        "On the left.",
        (42, 46),
        0,
        Cycle(&[0, 1]),
        &[does("Four points", &[Hit(5, 4)]), does("Scrape", &[Hit(9, 1), Give(S::Salted, 2)])],
    ),
    guest(
        G::Knife,
        "Knife",
        "On the right, with the blade inwards.",
        (42, 46),
        0,
        Cycle(&[1, 0]),
        &[does("Carve", &[Hit(23, 1)]), does("Polish", &[Block(8), Gain(S::Anger, 1)])],
    ),
    guest(
        G::Spoon,
        "Spoon",
        "Above the plate. It does not complain.",
        (46, 51),
        0,
        Cycle(&[0, 1]),
        &[
            does("Hold up", &[BlockAll(10)]),
            does("Tap on the glass", &[Hit(10, 1), Give(S::Limp, 1)]),
        ],
    ),
    guest(
        G::Oyster,
        "Oyster",
        "Has thought about it and would rather not.",
        (59, 66),
        42,
        Cycle(&[0, 1, 2]),
        &[
            does("Open up", &[Lose(S::ShutTight)]),
            does("Squirt", &[Hit(16, 1)]),
            does("Snap shut", &[Hit(24, 1), Gain(S::ShutTight, 1)]),
        ],
    )
    .with(&[(S::ShutTight, 1)]),
    guest(
        G::Fondue,
        "Fondue",
        "Whoever loses the bread has to sing.",
        (92, 99),
        51,
        Cycle(&[0, 1, 2]),
        &[
            does("Dip", &[Hit(13, 1), Pull(2)]),
            does("Pull strings", &[Hit(15, 1), Give(S::Tangled, 2)]),
            does("Bubble", &[Give(S::Burning, 10)]),
        ],
    ),
    guest(
        G::Waiter,
        "The Waiter",
        "Gone, but still at work.",
        (70, 77),
        46,
        Cycle(&[1, 0, 2]),
        &[
            does("May I take that?", &[Hit(10, 1), ClearRaw]),
            does("The bill", &[Hit(23, 1)]),
            does("Bow", &[Block(10), Give(S::Limp, 2)]),
        ],
    ),
    // Big appetites
    guest(
        G::Candelabra,
        "The Candelabra",
        "Romantic, from a distance.",
        (134, 143),
        0,
        Cycle(&[0, 1, 0, 2]),
        &[
            does("Burn bright", &[HitPer(7, S::Candles)]),
            does("Dripping wax", &[Give(S::Burning, 6), Give(S::Tangled, 2)]),
            does("Light up", &[Block(14), Gain(S::Candles, 3)]),
        ],
    )
    .big()
    .with(&[(S::Candles, 5)]),
    guest(
        G::DessertTrolley,
        "The Dessert Trolley",
        "One wheel squeaks. You will hear it in your sleep.",
        (136, 145),
        0,
        Cycle(&[0, 1, 2]),
        &[
            does("Roll in", &[Bring(&[G::Profiterole]), Block(8)]),
            does("Bump", &[Hit(22, 1)]),
            does("With cream", &[Hit(9, 1), GainAll(S::Anger, 1)]),
        ],
    )
    .big(),
    guest(
        G::Profiterole,
        "Profiterole",
        "Filled fresh. That was a while ago.",
        (20, 24),
        15,
        Cycle(&[0, 1]),
        &[does("Bounce", &[Hit(9, 1)]), does("Spill the cream", &[Hit(5, 1), HealAll(6)])],
    ),
    // At dinner
    guest(
        G::Critic,
        "The Critic",
        "A table for one, and a second notebook.",
        (252, 252),
        143,
        Cycle(&[0, 1, 3, 2]),
        &[
            does("Take a note", &[Hit(12, 1), Give(S::Limp, 2)]),
            does("One star", &[Hit(29, 1)]),
            does("Three pages", &[Hit(8, 4)]),
            does("Dab with the napkin", &[Block(20), Give(S::Salted, 3)]),
        ],
    )
    .boss()
    .with(&[(S::FineTaste, 2)]),
    guest(
        G::WeddingCake,
        "The Wedding Cake",
        "The couple on top has seen everything.",
        (54, 54),
        0,
        Tiers(&[&[0, 1], &[2, 3], &[5, 4], &[6, 7], &[9, 8]]),
        &[
            // Fruit cake
            does("Raisins", &[Hit(11, 1), Block(12)]),
            does("Very dense", &[Hit(22, 1)]),
            // Chocolate
            does("Crumble", &[Hit(9, 3)]),
            does("Ganache", &[Hit(12, 1), Give(S::Tangled, 3)]),
            // Cream
            does("Buttercream", &[Block(16), HealAll(8)]),
            does("Slide", &[Hit(20, 1), Give(S::Limp, 1)]),
            // Sugar flowers
            does("Sugar flowers", &[Hit(13, 1), Mess(CardId::Splinter, 2, Pile::Discard)]),
            does("Fondant", &[Hit(26, 1)]),
            // The couple
            does("The first dance", &[Hit(7, 5)]),
            does("The speech", &[Gain(S::Anger, 2), Give(S::Salted, 3)]),
        ],
    )
    .boss()
    .with(&[(S::Tiers, 5)]),
];
