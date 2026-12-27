//! The Hearth: one room, and the fire that nobody turned off.

use super::Deed::{Block, Gain, Give, Hit, Mess};
use super::GuestId as G;
use super::Mind::Cycle;
use super::{GuestDef, does, guest};
use crate::content::cards::{CardId, Pile};
use crate::content::status::Status as S;

pub static GUESTS: &[GuestDef] = &[guest(
    G::Hearth,
    "The Hearth",
    "It only wanted somebody to stay for dinner.",
    (320, 320),
    190,
    Cycle(&[0, 2, 3, 1]),
    &[
        does("Embers", &[Give(S::Burning, 9), Mess(CardId::Soot, 1, Pile::Draw)]),
        does("Roar", &[Hit(29, 1)]),
        does("Sparks", &[Hit(6, 4)]),
        does("Draught", &[Block(16), Gain(S::Anger, 2)]),
    ],
)
.boss()
.with(&[(S::Devours, 2)])];
