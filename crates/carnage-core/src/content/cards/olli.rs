//! The cards of Olli, the Dishwasher. They pile plates up, throw them and wash them.

use super::CardId as C;
use super::Rarity::{Basic, Common, Rare, Uncommon};
use super::{
    CardDef, Cond, Count, Do, N, To, attack, block, dish, draw, feed, gain, give, give_all, habit,
    heal, heat, hit, is, plates, trick,
};
use crate::content::status::Status as S;

pub static CARDS: &[CardDef] = &[
    attack(C::WetTowel, "Wet Towel", Basic, 1, &[hit(7)]),
    trick(C::RubberGloves, "Rubber Gloves", Basic, 1, &[block(6)]),
    trick(C::StackUp, "Stack Up", Basic, 0, &[plates(3)]),
    attack(C::Frisbee, "Frisbee", Basic, 1, &[Do::Throw(To::Target, is(3), is(5))]),
    trick(C::Suds, "Suds", Common, 1, &[Do::Wash(is(3), is(4))]),
    attack(C::Rattle, "Rattle", Common, 1, &[hit(6), plates(2)]),
    trick(C::ClearTheTable, "Clear the Table", Common, 1, &[block(6), plates(2)]),
    trick(C::SlipperyFloor, "Slippery Floor", Common, 1, &[give_all(S::Limp, 1), plates(2)]),
    dish(
        C::LeftoverPie,
        "Leftover Pie",
        Common,
        1,
        (1, 3),
        [&[feed(3)], &[feed(8), plates(1)], &[hit(5)]],
    ),
    attack(C::Saucer, "Saucer", Common, 0, &[Do::Throw(To::Target, is(1), is(7))]),
    attack(C::ScrubHard, "Scrub Hard", Common, 1, &[hit(9)]),
    trick(C::HotWater, "Hot Water", Common, 1, &[draw(2), plates(1)]),
    dish(
        C::StaffMeal,
        "Staff Meal",
        Common,
        1,
        (2, 5),
        [&[block(3)], &[block(9), heal(3)], &[block(4)]],
    ),
    attack(C::GreasyPan, "Greasy Pan", Uncommon, 2, &[hit(13), give(S::Burning, 6)]),
    trick(C::TallStack, "Tall Stack", Uncommon, 1, &[plates(5), block(4)]),
    attack(C::LetItFall, "Let It Fall", Uncommon, 2, &[Do::DropPile(is(3))]),
    habit(C::DishRack, "Dish Rack", Uncommon, 1, &[gain(S::DishRack, 5)]),
    habit(C::RinseCycle, "Rinse Cycle", Uncommon, 1, &[gain(S::RinseCycle, 2)]),
    habit(C::Clatter, "Clatter", Uncommon, 1, &[gain(S::Clatter, 2)]),
    trick(C::SoapBubbles, "Soap Bubbles", Uncommon, 1, &[block(6), gain(S::Foam, 5)]),
    trick(
        C::Juggling,
        "Juggling",
        Uncommon,
        1,
        &[Do::Either(Cond::HasPlates(5), &[draw(4)], &[draw(2)])],
    ),
    habit(C::LongShift, "Long Shift", Uncommon, 1, &[gain(S::LongShift, 2)]),
    attack(C::BrokenChina, "Broken China", Rare, 2, &[Do::ThrowAll(To::Random, is(6))]),
    trick(C::FullSink, "Full Sink", Rare, 1, &[Do::Block(N::Per(2, Count::Plates))]),
    habit(C::Unbreakable, "Unbreakable", Rare, 2, &[gain(S::Unbreakable, 1)]),
    trick(
        C::FiveMinutes,
        "Five Minutes Off",
        Rare,
        0,
        &[Do::Either(Cond::HasPlates(6), &[heat(3)], &[heat(1)])],
    )
    .used_up(),
    habit(C::ConveyorBelt, "Conveyor Belt", Rare, 2, &[gain(S::ConveyorBelt, 1)]),
];
