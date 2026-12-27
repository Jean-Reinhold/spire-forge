//! Cards that belong to nobody. Every cook can find them, and most of them are about the stove.

use super::CardId as C;
use super::Rarity::{Common, Rare, Special, Uncommon};
use super::{
    CardDef, Do, NEVER, To, attack, block, dish, feed, feed_all, gain, habit, heal, heat, hit, is,
    trick,
};
use crate::content::status::Status as S;

pub static CARDS: &[CardDef] = &[
    attack(C::ButterKnife, "Butter Knife", Common, 0, &[hit(3), block(3)]),
    trick(C::CleanPlate, "Clean Plate", Common, 1, &[block(6), Do::Cleanse]),
    trick(C::PeaceOffering, "Peace Offering", Common, 1, &[feed(8)]).used_up(),
    dish(C::BoiledEgg, "Boiled Egg", Common, 0, (1, 3), [&[feed(1)], &[feed(5)], &[hit(4)]]),
    dish(
        C::FrozenPizza,
        "Frozen Pizza",
        Common,
        1,
        (2, 4),
        [&[hit(5)], &[feed(8), hit(8)], &[hit(10)]],
    ),
    dish(C::RiceCooker, "Rice Cooker", Uncommon, 1, (2, NEVER), [&[block(4)], &[block(14)], &[]]),
    trick(C::HighFlame, "High Flame", Uncommon, 0, &[Do::CookAll(is(1))]),
    habit(C::LowFlame, "Low Flame", Uncommon, 1, &[gain(S::LowFlame, 2)]),
    habit(C::ExtraBurner, "Extra Burner", Uncommon, 1, &[Do::Burner(is(1))]),
    trick(C::OrderUp, "Order Up", Uncommon, 1, &[Do::FinishAll]),
    trick(C::StrongCoffee, "Strong Coffee", Uncommon, 0, &[heat(2)]).used_up(),
    attack(C::FoodFight, "Food Fight", Uncommon, 2, &[Do::Hits(To::Random, is(5), is(4))]),
    habit(C::HouseSpecial, "House Special", Rare, 2, &[gain(S::HouseSpecial, 1)]),
    habit(C::LongArms, "Long Arms", Rare, 2, &[gain(S::LongArms, 1)]),
    habit(C::SlowCooker, "Slow Cooker", Rare, 1, &[gain(S::SlowCooker, 3)]),
    dish(
        C::Banquet,
        "Banquet",
        Rare,
        3,
        (2, 4),
        [&[feed_all(4)], &[feed_all(15), block(15)], &[block(8)]],
    ),
    dish(C::MothersBread, "Mother's Bread", Special, 1, (1, NEVER), [&[heal(2)], &[heal(7)], &[]])
        .used_up(),
    attack(C::SilverSpoon, "Silver Spoon", Special, 0, &[hit(4), feed(3)]),
];
