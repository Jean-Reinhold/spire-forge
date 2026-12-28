//! The Kitchen: hot, loud, and everything has a handle.

use super::Deed::{Block, BlockAll, Chill, Gain, GainAll, Give, Hit, Mess};
use super::GuestId as G;
use super::Mind::{Cycle, Mixed};
use super::{GuestDef, does, guest};
use crate::content::cards::{CardId, Pile};
use crate::content::status::Status as S;

pub static GUESTS: &[GuestDef] = &[
    guest(
        G::Lobster,
        "Lobster",
        "Got out of the pot and never talks about it.",
        (62, 68),
        42,
        Cycle(&[0, 1, 2]),
        &[
            does("Snip", &[Hit(16, 1)]),
            does("Both claws", &[Hit(10, 2)]),
            does("Into the corner", &[Block(13)]),
        ],
    )
    .with(&[(S::Shell, 7)]),
    guest(
        G::Spaghetti,
        "Spaghetti",
        "One noodle. Nobody has found the other end.",
        (51, 57),
        37,
        Cycle(&[0, 1, 2]),
        &[
            does("Wrap", &[Hit(8, 1), Give(S::Tangled, 3)]),
            does("Whip", &[Hit(5, 4)]),
            does("Slurp", &[Hit(18, 1)]),
        ],
    ),
    guest(
        G::HotPan,
        "Hot Pan",
        "The handle is hot, too.",
        (46, 51),
        0,
        Cycle(&[0, 1, 2]),
        &[
            does("Sizzle", &[Give(S::Burning, 7)]),
            does("Swing", &[Hit(16, 1)]),
            does("Spit", &[Hit(6, 2), Give(S::Burning, 2)]),
        ],
    ),
    guest(
        G::Whisk,
        "Whisk",
        "Goes round in circles and is proud of it.",
        (35, 40),
        0,
        Cycle(&[0, 1]),
        &[does("Whip", &[Hit(4, 4)]), does("Stiff peaks", &[Hit(7, 1), Gain(S::Anger, 1)])],
    ),
    guest(
        G::Ladle,
        "Ladle",
        "Always there when Whisk needs somebody.",
        (40, 44),
        0,
        Cycle(&[0, 1, 2]),
        &[
            does("A little more", &[GainAll(S::Anger, 1), Block(6)]),
            does("Cover", &[BlockAll(9)]),
            does("Knock", &[Hit(12, 1)]),
        ],
    ),
    guest(
        G::Blender,
        "Blender",
        "The lid is somewhere.",
        (57, 64),
        0,
        Cycle(&[0, 1, 2, 3]),
        &[
            does("Speed one", &[Hit(7, 1)]),
            does("Speed two", &[Hit(7, 2)]),
            does("Speed three", &[Hit(7, 4)]),
            does("Cool down", &[Block(12)]),
        ],
    ),
    guest(
        G::Dumpling,
        "Dumpling",
        "You never know what is inside. Neither do they.",
        (22, 26),
        16,
        Mixed(&[(0, 3), (1, 2), (2, 2)]),
        &[
            does("Bounce", &[Hit(8, 1)]),
            does("Hot filling", &[Hit(4, 1), Give(S::Burning, 3)]),
            does("Fold", &[Block(7)]),
        ],
    )
    .with(&[(S::Steam, 1)]),
    guest(
        G::Inspector,
        "The Inspector",
        "Came for a check in 1926 and never left.",
        (53, 59),
        35,
        Cycle(&[1, 2, 0]),
        &[
            does("Take a note", &[Hit(10, 1), Mess(CardId::Grease, 1, Pile::Draw)]),
            does("Close a burner", &[Chill(1, 3), Block(8)]),
            does("The fine", &[Hit(19, 1)]),
        ],
    ),
    guest(
        G::RawEgg,
        "Raw Egg",
        "Please do not startle it.",
        (26, 31),
        20,
        Cycle(&[1, 0]),
        &[does("Tremble", &[Block(6)]), does("Roll", &[Hit(7, 1)])],
    )
    .with(&[(S::Nervous, 3)]),
    // Big appetites
    guest(
        G::KnifeBlock,
        "The Knife Block",
        "Six slots, nine knives.",
        (95, 101),
        0,
        Cycle(&[0, 1, 2, 3]),
        &[
            does("Two knives", &[Hit(8, 2)]),
            does("Three knives", &[Hit(8, 3)]),
            does("All that are left", &[Hit(8, 4)]),
            does("Pick them up", &[Block(20), Gain(S::Anger, 1)]),
        ],
    )
    .big(),
    guest(
        G::GreaseFire,
        "Grease Fire",
        "Whatever you do, do not pour water on it.",
        (86, 92),
        0,
        Cycle(&[0, 1, 2]),
        &[
            does("Flare up", &[Give(S::Burning, 8)]),
            does("Lick", &[Hit(18, 1)]),
            does("Spread", &[Hit(6, 3)]),
        ],
    )
    .big()
    .with(&[(S::HotGrease, 2)]),
    // At dinner
    guest(
        G::Freezer,
        "The Freezer",
        "The light inside goes out when nobody looks. They say.",
        (200, 200),
        0,
        Cycle(&[0, 1, 2, 3]),
        &[
            does("Cold air", &[Hit(12, 1), Chill(4, 1)]),
            does("Icicles", &[Hit(7, 3)]),
            does("Leave the door open", &[Block(14), Give(S::Chilled, 1)]),
            does("Slam", &[Hit(26, 1)]),
        ],
    )
    .boss(),
    guest(
        G::EspressoMachine,
        "The Espresso Machine",
        "Has not slept for a hundred years.",
        (174, 174),
        0,
        Cycle(&[0, 1, 2, 3]),
        &[
            does("Shot", &[Hit(12, 1)]),
            does("Grind", &[Block(9), Gain(S::Anger, 1)]),
            does("Crema", &[Hit(5, 3)]),
            does("Steam wand", &[Give(S::Burning, 6)]),
        ],
    )
    .boss()
    .with(&[(S::DoubleShot, 1)]),
];
