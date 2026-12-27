//! Messes. Cards stay in the hand from turn to turn, so a mess takes the place of a good
//! card until somebody deals with it. Every mess has its own way out, and the fire takes all.

use super::CardId as C;
use super::Rarity::Special;
use super::{CardDef, Cost, Do, Kind, card, gain, is};
use crate::content::status::Status as S;

const fn mess(id: C, name: &'static str, cost: Cost, does: &'static [Do]) -> CardDef {
    card(id, name, Kind::Mess, Special, cost, does).used_up()
}

pub static CARDS: &[CardDef] = &[
    mess(C::Stink, "Stink", Cost::Heat(1), &[]),
    mess(C::Soot, "Soot", Cost::None, &[]),
    mess(C::Splinter, "Splinter", Cost::Heat(0), &[Do::Hurt(is(2))]).nags(&[Do::Hurt(is(1))]),
    mess(C::Grease, "Grease", Cost::Heat(0), &[gain(S::Tangled, 1)]),
];
