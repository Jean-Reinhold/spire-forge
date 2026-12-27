//! The cards of Moss, the Forager. They bring finds into the hand and make use of them.

use super::CardId as C;
use super::Rarity::{Basic, Common, Rare, Uncommon};
use super::{
    CardDef, Count, Do, N, NEVER, To, attack, block, dish, draw, feed, forage, gain, give,
    give_all, habit, heal, heat, hit, is, trick,
};
use crate::content::status::Status as S;

pub static CARDS: &[CardDef] = &[
    attack(C::WalkingStick, "Walking Stick", Basic, 1, &[hit(7)]),
    trick(C::ThickCoat, "Thick Coat", Basic, 1, &[block(6)]),
    trick(C::Basket, "Basket", Basic, 1, &[forage(2), block(3)]),
    dish(C::MushroomSoup, "Mushroom Soup", Basic, 1, (1, 3), [&[feed(3)], &[feed(9)], &[block(4)]]),
    trick(C::Rummage, "Rummage", Common, 0, &[forage(1)]),
    attack(C::Pinecone, "Pinecone", Common, 1, &[hit(6), forage(1)]),
    trick(C::UnderTheLeaves, "Under the Leaves", Common, 1, &[block(6), forage(1)]),
    attack(C::NettleWhip, "Nettle Whip", Common, 1, &[hit(4), give(S::Burning, 5)]),
    trick(
        C::TrailMix,
        "Trail Mix",
        Common,
        1,
        &[Do::Feed(To::Target, N::Plus(4, 2, Count::Finds))],
    ),
    attack(C::AcornRain, "Acorn Rain", Common, 1, &[Do::Hits(To::Random, is(3), is(4))]),
    trick(C::MossBed, "Moss Bed", Common, 1, &[block(7), heal(1)]),
    dish(
        C::BerryCrumble,
        "Berry Crumble",
        Common,
        1,
        (1, 2),
        [&[feed(3)], &[feed(11)], &[give_all(S::Burning, 3)]],
    ),
    trick(C::FollowTheTrail, "Follow the Trail", Common, 0, &[draw(2), Do::Toss(is(1))]),
    trick(C::BigBasket, "Big Basket", Uncommon, 2, &[forage(4)]),
    trick(C::Sparks, "Sparks", Uncommon, 1, &[give_all(S::Burning, 5)]),
    habit(C::SharpEyes, "Sharp Eyes", Uncommon, 1, &[gain(S::SharpEyes, 1)]),
    trick(C::Compost, "Compost", Uncommon, 1, &[Do::TossFinds(&[block(5)]), draw(1)]),
    trick(C::FieldGuide, "Field Guide", Uncommon, 0, &[Do::Learn, draw(1)]).used_up(),
    trick(C::WildGarlic, "Wild Garlic", Uncommon, 1, &[give_all(S::Limp, 1), block(4)]),
    dish(C::ForestStew, "Forest Stew", Uncommon, 2, (2, NEVER), [&[feed(5)], &[feed(20)], &[]]),
    habit(C::NettleHedge, "Nettle Hedge", Uncommon, 1, &[gain(S::NettleHedge, 3)]),
    habit(C::Squirrel, "Squirrel", Uncommon, 1, &[gain(S::Squirrel, 3)]),
    habit(C::OldForest, "Old Forest", Rare, 2, &[gain(S::OldForest, 3)]),
    trick(C::DrySummer, "Dry Summer", Rare, 1, &[Do::DoubleBurning(To::All)]).used_up(),
    trick(C::FullBasket, "Full Basket", Rare, 1, &[Do::ForageFull]).used_up(),
    trick(C::Truffle, "Truffle", Rare, 0, &[heat(2), draw(1), Do::Coins(is(10))]).used_up(),
    attack(C::Beehive, "Beehive", Rare, 2, &[Do::Hits(To::Random, is(4), is(6))]),
];
