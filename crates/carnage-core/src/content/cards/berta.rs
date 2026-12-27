//! The cards of Berta, the Butcher. They get Edge and decide how to spend it.

use super::CardId as C;
use super::Rarity::{Basic, Common, Rare, Uncommon};
use super::{
    CardDef, Cond, Count, Do, N, To, attack, block, dish, draw, gain, give, habit, heal, heat, hit,
    hit_all, hits, is, trick,
};
use crate::content::status::Status as S;

pub static CARDS: &[CardDef] = &[
    attack(C::KitchenKnife, "Kitchen Knife", Basic, 1, &[hit(7)]),
    trick(C::PotLid, "Pot Lid", Basic, 1, &[block(6)]),
    trick(C::Whetstone, "Whetstone", Basic, 0, &[gain(S::Edge, 3)]),
    dish(C::SundayRoast, "Sunday Roast", Basic, 2, (1, 4), [&[hit(5)], &[hit(11)], &[hit(7)]])
        .portions(3),
    attack(C::FlickOfTheWrist, "Flick of the Wrist", Common, 0, &[hit(4)]),
    attack(C::ChopChop, "Chop-Chop", Common, 1, &[hits(4, 2)]),
    attack(C::Fillet, "Fillet", Common, 1, &[hit(8), Do::If(Cond::HasEdge(3), &[draw(1)])]),
    trick(C::Hone, "Hone", Common, 1, &[gain(S::Edge, 4), block(4)]),
    attack(C::DryRub, "Dry Rub", Common, 1, &[hit(4), give(S::Salted, 3)]),
    dish(
        C::PorkChop,
        "Pork Chop",
        Common,
        1,
        (1, 3),
        [&[hit(4)], &[hit(13)], &[give(S::Burning, 4)]],
    ),
    dish(C::Sausages, "Sausages", Common, 1, (1, 5), [&[hit(2)], &[hit(4)], &[hit(3)]]).portions(4),
    trick(C::ThickApron, "Thick Apron", Common, 1, &[Do::Block(N::Plus(5, 1, Count::Edge))]),
    dish(
        C::BoneBroth,
        "Bone Broth",
        Common,
        1,
        (2, 6),
        [&[block(4)], &[block(10), heal(3)], &[block(6)]],
    ),
    attack(C::BoneSaw, "Bone Saw", Uncommon, 2, &[hits(5, 3)]),
    trick(C::KitchenTwine, "Kitchen Twine", Uncommon, 1, &[give(S::Limp, 3), block(4)]),
    habit(C::MorningHone, "Morning Hone", Uncommon, 1, &[gain(S::MorningHone, 2)]),
    attack(C::BigCleaver, "The Big Cleaver", Uncommon, 2, &[Do::HitDeep(is(14))]),
    dish(C::PrimeRib, "Prime Rib", Uncommon, 2, (2, 4), [&[hit(8)], &[hit(32)], &[hit(14)]]),
    attack(C::ButterflyCut, "Butterfly Cut", Uncommon, 1, &[hit_all(7)]),
    habit(C::CounterService, "Counter Service", Uncommon, 1, &[gain(S::CounterService, 4)]),
    trick(C::WasteNothing, "Waste Nothing", Uncommon, 1, &[Do::TossFor(3, &[block(4)])]),
    attack(
        C::CleanCut,
        "Clean Cut",
        Uncommon,
        1,
        &[Do::SpendEdge(&[Do::Hit(To::Target, N::Plus(6, 2, Count::Edge))])],
    ),
    habit(C::GoodKnife, "The Good Knife", Rare, 2, &[gain(S::GoodKnife, 1)]),
    dish(C::WholeHog, "Whole Hog", Rare, 3, (2, 5), [&[hit_all(5)], &[hit_all(13)], &[hit_all(7)]])
        .portions(3),
    attack(
        C::LunchRush,
        "Lunch Rush",
        Rare,
        2,
        &[Do::Hits(To::Target, is(5), N::Per(1, Count::Hand))],
    ),
    attack(
        C::LastCut,
        "Last Cut",
        Rare,
        1,
        &[hit(12), Do::If(Cond::SomebodyLeft, &[heat(2), draw(2)])],
    ),
    habit(C::FortyYears, "Forty Years", Rare, 2, &[gain(S::FortyYears, 1)]),
];
