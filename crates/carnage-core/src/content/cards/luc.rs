//! The cards of Luc, the Pastry Chef. They build the cake, protect it and cut it.

use super::CardId as C;
use super::Layer::{Candle, Cream, Jam, Sponge};
use super::Rarity::{Basic, Common, Rare, Uncommon};
use super::{
    CardDef, Count, Do, Layer, N, Pile, To, attack, block, dish, draw, feed, gain, give, habit,
    heat, hit, is, layer, trick,
};
use crate::content::status::Status as S;

pub static CARDS: &[CardDef] = &[
    attack(C::RollingPin, "Rolling Pin", Basic, 1, &[hit(7)]),
    trick(C::FlourCloud, "Flour Cloud", Basic, 1, &[block(6)]),
    trick(C::SpongeCake, "Sponge Cake", Basic, 1, &[layer(Sponge, 2), block(3)]),
    trick(C::CutTheCake, "Cut the Cake", Basic, 1, &[Do::Cut, draw(1)]),
    trick(C::WhippedCream, "Whipped Cream", Common, 1, &[layer(Cream, 1), block(5)]),
    attack(C::RaspberryJam, "Raspberry Jam", Common, 1, &[layer(Jam, 1), hit(5)]),
    trick(C::Caramel, "Caramel", Common, 1, &[layer(Layer::Caramel, 1), give(S::Burning, 4)]),
    trick(C::SliceOfCake, "A Slice of Cake", Common, 0, &[Do::Slice, draw(1)]),
    trick(C::PipingBag, "Piping Bag", Common, 1, &[block(5), draw(1)]),
    dish(
        C::Croissants,
        "Croissants",
        Common,
        1,
        (1, 2),
        [&[feed(3)], &[feed(8), block(4)], &[hit(6)]],
    ),
    trick(C::Macarons, "Macarons", Common, 1, &[Do::Feeds(To::Random, is(2), is(3))]),
    trick(C::CakeStand, "Cake Stand", Common, 1, &[block(8), gain(S::CakeStand, 1)]),
    trick(C::SugarRush, "Sugar Rush", Common, 0, &[heat(2), gain(S::Chilled, 1)]),
    trick(C::LayerCake, "Layer Cake", Uncommon, 2, &[Do::RandomLayers(is(4))]),
    trick(C::Frosting, "Frosting", Uncommon, 1, &[Do::CopyTop(is(2))]),
    trick(C::TasteTest, "Taste Test", Uncommon, 1, &[Do::Heal(N::Per(1, Count::Layers))]).used_up(),
    dish(
        C::PuffPastry,
        "Puff Pastry",
        Uncommon,
        1,
        (2, 3),
        [&[feed(2)], &[feed(17)], &[Do::Make(C::Soot, is(1), Pile::Discard)]],
    ),
    habit(C::SteadyHands, "Steady Hands", Uncommon, 1, &[gain(S::SteadyHands, 1)]),
    trick(C::SweetTalk, "Sweet Talk", Uncommon, 1, &[give(S::Limp, 2), feed(3)]),
    trick(C::BirthdayCandles, "Birthday Candles", Uncommon, 1, &[layer(Candle, 2)]),
    habit(C::Proofing, "Proofing", Uncommon, 1, &[gain(S::Proofing, 1)]),
    habit(C::SweetTooth, "Sweet Tooth", Uncommon, 1, &[gain(S::SweetTooth, 3)]),
    trick(C::DoubleDecker, "Double Decker", Rare, 2, &[Do::DoubleCake]).used_up(),
    trick(C::CakeForEverybody, "Cake for Everybody", Rare, 2, &[Do::CutForAll]),
    habit(C::Perfectionist, "Perfectionist", Rare, 2, &[gain(S::Perfectionist, 1)]),
    trick(C::GoldLeaf, "Gold Leaf", Rare, 1, &[Do::CutAndKeep]).used_up(),
    trick(C::TallOrder, "Tall Order", Rare, 1, &[Do::Block(N::Per(3, Count::Layers))]),
];
