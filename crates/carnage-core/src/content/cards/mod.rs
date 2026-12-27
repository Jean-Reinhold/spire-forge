//! All cards as tables.
//!
//! A card is made of effects. The fight carries them out, and [`crate::text`] writes the
//! text of the card from the same effects, so text and rule cannot disagree.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use super::cooks::CookId;
use super::status::Status;

mod berta;
mod finds;
mod ids;
mod luc;
mod moss;
mod olli;
mod pantry;
mod trouble;

pub use finds::Meaning;
pub use ids::CardId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Kind {
    Attack,
    Trick,
    /// Goes on the stove and is served later.
    Dish,
    /// Stays for the whole fight.
    Habit,
    /// A small free card from the forest.
    Find,
    /// Useless. Somebody else put it there.
    Mess,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Rarity {
    /// Part of a starting deck.
    Basic,
    Common,
    Uncommon,
    Rare,
    /// Only other cards and stories give it.
    Special,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cost {
    Heat(i32),
    /// The card cannot be played. It can still go into the fire.
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Pile {
    Hand,
    Draw,
    Discard,
    /// Used-up cards.
    Gone,
}

/// Whom an effect reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To {
    /// The guest that the player chose.
    Target,
    All,
    /// A new roll for every hit.
    Random,
}

/// Things that a card can count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Count {
    Edge,
    /// Cards in the hand, without the played one.
    Hand,
    Finds,
    Layers,
    Plates,
    /// Dishes on the stove.
    Dishes,
}

/// A number in a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum N {
    Is(i32),
    /// So much for each.
    Per(i32, Count),
    /// So much, and so much more for each.
    Plus(i32, i32, Count),
}

/// A layer of the cake.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Layer {
    Sponge,
    Cream,
    Jam,
    Caramel,
    Candle,
}

impl Layer {
    pub const ALL: [Self; 5] = [Self::Sponge, Self::Cream, Self::Jam, Self::Caramel, Self::Candle];

    pub fn name(self) -> &'static str {
        match self {
            Self::Sponge => "Sponge",
            Self::Cream => "Cream",
            Self::Jam => "Jam",
            Self::Caramel => "Caramel",
            Self::Candle => "Candle",
        }
    }

    /// What the layer does at the bottom of the cake.
    pub fn base(self) -> i32 {
        match self {
            Self::Sponge | Self::Candle => 3,
            Self::Cream | Self::Jam => 4,
            Self::Caramel => 2,
        }
    }
}

/// A question that a card asks while it works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cond {
    HasEdge(i32),
    HasPlates(i32),
    HasLayers(i32),
    /// This card made a guest leave.
    SomebodyLeft,
    /// The first sign of the target is a hit.
    TargetWillHit,
    TargetHas(Status),
    NothingOnStove,
}

/// One effect of a card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    // Damage and food
    Hit(To, N),
    /// Damage, and how often.
    Hits(To, N, N),
    /// Edge counts twice.
    HitDeep(N),
    Feed(To, N),
    /// Food, and how often.
    Feeds(To, N, N),

    // The cook
    Block(N),
    Heal(N),
    /// The cook loses health.
    Hurt(N),
    Gain(Status, N),
    /// Everything bad on the cook goes away.
    Cleanse,
    Coins(N),

    // The guests
    Give(To, Status, N),
    DoubleBurning(To),

    // Cards
    Heat(N),
    Draw(N),
    Toss(N),
    /// Up to that many cards of the hand, and what happens for each of them.
    TossFor(i32, &'static [Self]),
    Make(CardId, N, Pile),
    /// The player takes cards from a pile.
    Take(Pile, N),

    // The stove
    /// Everything on the stove is served to the target.
    ServeAll,
    CookAll(N),
    FinishAll,
    Burner(N),

    // Berta
    /// The effects, and then all Edge is gone.
    SpendEdge(&'static [Self]),

    // Moss
    Forage(N),
    /// Until the hand is full.
    ForageFull,
    /// One mushroom that nobody knows yet.
    Learn,
    /// All finds in the hand, and what happens for each of them.
    TossFinds(&'static [Self]),
    /// Which of the four mushrooms it is.
    Mushroom(u8),

    // Luc
    Layer(Layer, N),
    RandomLayers(N),
    /// The top layer again, so many times.
    CopyTop(N),
    /// Serves only the top layer.
    Slice,
    Cut,
    /// What goes to one guest goes to everybody.
    CutForAll,
    /// The cake stays.
    CutAndKeep,
    DoubleCake,

    // Olli
    Plates(N),
    /// Up to so many plates, and the damage of each.
    Throw(To, N, N),
    /// All plates, and the damage of each.
    ThrowAll(To, N),
    /// Up to so many plates, and the Block for each.
    Wash(N, N),
    /// All plates fall on the guests: damage to everybody for each plate.
    DropPile(N),

    // Together
    If(Cond, &'static [Self]),
    Either(Cond, &'static [Self], &'static [Self]),
}

impl Do {
    /// The player has to choose a guest for it.
    pub fn aims(&self) -> bool {
        match self {
            Self::Hit(to, _)
            | Self::Hits(to, ..)
            | Self::Feed(to, _)
            | Self::Feeds(to, ..)
            | Self::Give(to, ..)
            | Self::DoubleBurning(to)
            | Self::Throw(to, ..)
            | Self::ThrowAll(to, _) => *to == To::Target,
            Self::HitDeep(_) | Self::ServeAll | Self::Slice | Self::Cut | Self::CutAndKeep => true,
            Self::SpendEdge(inner)
            | Self::TossFor(_, inner)
            | Self::TossFinds(inner)
            | Self::If(_, inner) => inner.iter().any(Self::aims),
            Self::Either(_, yes, no) => yes.iter().chain(*no).any(Self::aims),
            _ => false,
        }
    }

    /// Whether a bigger number would change it, for the spices that make numbers bigger.
    pub fn has_size(&self) -> bool {
        match self {
            Self::Hit(..)
            | Self::Hits(..)
            | Self::HitDeep(_)
            | Self::Feed(..)
            | Self::Feeds(..)
            | Self::Block(_)
            | Self::Throw(..)
            | Self::ThrowAll(..)
            | Self::Wash(..)
            | Self::DropPile(_) => true,
            Self::SpendEdge(inner)
            | Self::TossFor(_, inner)
            | Self::TossFinds(inner)
            | Self::If(_, inner) => inner.iter().any(Self::has_size),
            Self::Either(_, yes, no) => yes.iter().chain(*no).any(Self::has_size),
            _ => false,
        }
    }
}

/// How far a dish is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum State {
    Raw,
    Done,
    Burnt,
}

/// For dishes that never burn.
pub const NEVER: u8 = u8::MAX;

/// What a card does on the stove.
#[derive(Clone, Copy)]
pub struct Cooking {
    /// Turns until it is done.
    pub ready: u8,
    /// Turns until it is burnt, or [`NEVER`].
    pub burns: u8,
    /// How often it can be served.
    pub portions: u8,
    pub raw: &'static [Do],
    pub done: &'static [Do],
    pub burnt: &'static [Do],
}

impl Cooking {
    pub fn does(&self, state: State) -> &'static [Do] {
        match state {
            State::Raw => self.raw,
            State::Done => self.done,
            State::Burnt => self.burnt,
        }
    }
}

#[derive(Clone, Copy)]
pub struct CardDef {
    pub id: CardId,
    pub name: &'static str,
    /// Nobody for cards of the pantry, finds and messes.
    pub cook: Option<CookId>,
    pub kind: Kind,
    pub rarity: Rarity,
    pub cost: Cost,
    /// What it does when it is played. Dishes do nothing then.
    pub does: &'static [Do],
    pub dish: Option<Cooking>,
    pub used_up: bool,
    /// What it does at the end of a turn while it is in the hand.
    pub nags: &'static [Do],
}

const fn card(
    id: CardId,
    name: &'static str,
    kind: Kind,
    rarity: Rarity,
    cost: Cost,
    does: &'static [Do],
) -> CardDef {
    CardDef {
        id,
        name,
        cook: None,
        kind,
        rarity,
        cost,
        does,
        dish: None,
        used_up: false,
        nags: &[],
    }
}

const fn attack(
    id: CardId,
    name: &'static str,
    rarity: Rarity,
    heat: i32,
    does: &'static [Do],
) -> CardDef {
    card(id, name, Kind::Attack, rarity, Cost::Heat(heat), does)
}

const fn trick(
    id: CardId,
    name: &'static str,
    rarity: Rarity,
    heat: i32,
    does: &'static [Do],
) -> CardDef {
    card(id, name, Kind::Trick, rarity, Cost::Heat(heat), does)
}

/// A habit gives one status, and the status does the rest.
const fn habit(
    id: CardId,
    name: &'static str,
    rarity: Rarity,
    heat: i32,
    does: &'static [Do],
) -> CardDef {
    card(id, name, Kind::Habit, rarity, Cost::Heat(heat), does)
}

/// `turns` are the turns until the dish is done and until it burns.
const fn dish(
    id: CardId,
    name: &'static str,
    rarity: Rarity,
    heat: i32,
    turns: (u8, u8),
    states: [&'static [Do]; 3],
) -> CardDef {
    let mut def = card(id, name, Kind::Dish, rarity, Cost::Heat(heat), &[]);
    let [raw, done, burnt] = states;
    def.dish = Some(Cooking { ready: turns.0, burns: turns.1, portions: 1, raw, done, burnt });
    def
}

impl CardDef {
    const fn portions(mut self, count: u8) -> Self {
        if let Some(cooking) = &mut self.dish {
            cooking.portions = count;
        }
        self
    }

    const fn used_up(mut self) -> Self {
        self.used_up = true;
        self
    }

    const fn nags(mut self, nags: &'static [Do]) -> Self {
        self.nags = nags;
        self
    }

    /// Everything that the card can ever do.
    pub fn all_effects(&self) -> impl Iterator<Item = &'static Do> {
        let dish = self.dish.iter().flat_map(|dish| [dish.raw, dish.done, dish.burnt]);
        std::iter::once(self.does).chain(dish).flatten()
    }

    pub fn has_size(&self) -> bool {
        self.all_effects().any(Do::has_size)
    }
}

// Short forms for the tables

const fn is(value: i32) -> N {
    N::Is(value)
}

const fn hit(damage: i32) -> Do {
    Do::Hit(To::Target, is(damage))
}

const fn hit_all(damage: i32) -> Do {
    Do::Hit(To::All, is(damage))
}

const fn hits(damage: i32, times: i32) -> Do {
    Do::Hits(To::Target, is(damage), is(times))
}

const fn feed(food: i32) -> Do {
    Do::Feed(To::Target, is(food))
}

const fn feed_all(food: i32) -> Do {
    Do::Feed(To::All, is(food))
}

const fn block(amount: i32) -> Do {
    Do::Block(is(amount))
}

const fn heal(amount: i32) -> Do {
    Do::Heal(is(amount))
}

const fn gain(status: Status, amount: i32) -> Do {
    Do::Gain(status, is(amount))
}

const fn give(status: Status, amount: i32) -> Do {
    Do::Give(To::Target, status, is(amount))
}

const fn give_all(status: Status, amount: i32) -> Do {
    Do::Give(To::All, status, is(amount))
}

const fn draw(count: i32) -> Do {
    Do::Draw(is(count))
}

const fn heat(amount: i32) -> Do {
    Do::Heat(is(amount))
}

const fn forage(count: i32) -> Do {
    Do::Forage(is(count))
}

const fn layer(layer: Layer, count: i32) -> Do {
    Do::Layer(layer, is(count))
}

const fn plates(count: i32) -> Do {
    Do::Plates(is(count))
}

/// All cards, in the order of [`CardId`].
static ALL: LazyLock<Vec<CardDef>> = LazyLock::new(|| {
    let of = |cook: CookId, cards: &'static [CardDef]| {
        cards.iter().map(move |def| CardDef { cook: Some(cook), ..*def })
    };
    let nobodys = [pantry::CARDS, finds::CARDS, trouble::CARDS];
    let mut all: Vec<CardDef> = of(CookId::Berta, berta::CARDS)
        .chain(of(CookId::Moss, moss::CARDS))
        .chain(of(CookId::Luc, luc::CARDS))
        .chain(of(CookId::Olli, olli::CARDS))
        .chain(nobodys.into_iter().flatten().copied())
        .collect();
    all.sort_by_key(|def| def.id);
    all
});

impl CardId {
    pub fn all() -> impl Iterator<Item = Self> {
        ALL.iter().map(|def| def.id)
    }

    pub fn def(self) -> &'static CardDef {
        let def = &ALL[self as usize];
        debug_assert_eq!(def.id, self, "every card has one entry in a table");
        def
    }
}

/// Cards that rewards and shops can offer to a cook, the pantry included.
pub fn offers(cook: CookId, rarity: Rarity) -> impl Iterator<Item = CardId> {
    ALL.iter()
        .filter(move |def| def.rarity == rarity && def.cook.is_none_or(|own| own == cook))
        .filter(|def| !matches!(def.kind, Kind::Mess | Kind::Find))
        .map(|def| def.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_card_has_exactly_one_entry() {
        for (place, id) in CardId::all().enumerate() {
            assert_eq!(id as usize, place, "{id:?} is missing or twice in the tables");
        }
    }

    #[test]
    fn a_dish_is_better_when_it_is_done() {
        fn size(effects: &[Do]) -> i32 {
            effects.iter().map(Do::worth).sum()
        }
        for def in ALL.iter() {
            let Some(dish) = &def.dish else { continue };
            assert!(dish.ready >= 1 && dish.burns > dish.ready, "{}", def.name);
            let (raw, done, burnt) = (size(dish.raw), size(dish.done), size(dish.burnt));
            assert!(done > raw && done > burnt, "{}: {raw}, {done}, {burnt}", def.name);
        }
    }

    impl Do {
        /// A rough value, only to compare the states of one dish.
        fn worth(&self) -> i32 {
            match self {
                Self::Hit(to, N::Is(n)) | Self::Give(to, _, N::Is(n)) => {
                    n * if *to == To::All { 2 } else { 1 }
                }
                Self::Feed(to, N::Is(n)) => n * if *to == To::All { 4 } else { 2 },
                Self::Block(N::Is(n)) | Self::Gain(_, N::Is(n)) => *n,
                Self::Heal(N::Is(n)) => n * 2,
                Self::Draw(N::Is(n)) | Self::Heat(N::Is(n)) => n * 4,
                Self::Plates(N::Is(n)) | Self::Forage(N::Is(n)) => n * 3,
                Self::Make(..) => -2,
                other => panic!("no value for {other:?}"),
            }
        }
    }
}
