//! What a fight leaves behind, and what is in the pantry.

use serde::{Deserialize, Serialize};

use crate::content::cards::Rarity;
use crate::content::guests::{Floor, Rank};
use crate::content::sauces::SauceId;
use crate::content::spices::Spice;
use crate::content::tools::{Tier, ToolId as T};
use crate::fight::DeckCard;

use super::{Choice, Refusal, Run, Source, Wish};

/// Health from a meal after a fight.
const MEAL: i32 = 6;
/// Percent of normal fights that leave a spice.
const SPICE: i32 = 25;

/// What lies on the table after a fight. The coins are in the pocket already.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loot {
    pub rank: Rank,
    pub coins: i32,
    /// From guests who left full.
    pub tips: i32,
    pub sauce: Option<SauceId>,
    pub spice: Option<Spice>,
    /// The cook takes one of them.
    pub tools: Vec<T>,
    /// The cook takes one of them, or eats.
    pub cards: Vec<DeckCard>,
}

/// Something in the pantry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Thing {
    Tool(T),
    Card(DeckCard),
    Sauces(SauceId, SauceId),
    Spice(Spice),
    Coins(i32),
}

impl Run {
    /// Health from eating after a fight. Nothing for somebody with a Golden Fork.
    pub fn meal(&self) -> Option<i32> {
        let spoon = if self.has(T::DessertSpoon) { 4 } else { 0 };
        (!self.has(T::GoldenFork)).then_some(MEAL + spoon)
    }

    pub(super) fn roll_loot(&mut self, rank: Rank, tips: i32) -> Loot {
        let (low, high) = match rank {
            Rank::Normal => (14, 20),
            Rank::Big => (30, 38),
            Rank::Boss => (70, 80),
        };
        let jar = if self.has(T::TipJar) { 8 } else { 0 };
        let coins = if self.has(T::CashRegister) { 0 } else { self.rng.between(low, high) + jar };
        self.get_coins(coins + tips);

        let sauce = self.rng.percent(self.luck);
        self.luck += if sauce { -10 } else { 10 };
        let sauce = sauce.then(|| self.roll_sauce());
        let spiced = rank != Rank::Normal || self.rng.percent(SPICE);
        let spice = spiced.then(|| self.roll_spice());
        let tools = match rank {
            Rank::Normal => Vec::new(),
            Rank::Big => {
                let tier = self.rng.weighted(&[
                    (Tier::Common, 45),
                    (Tier::Uncommon, 37),
                    (Tier::Rare, 18),
                ]);
                self.roll_tool(tier, &[]).into_iter().collect()
            }
            Rank::Boss => self.roll_signatures(),
        };
        Loot { rank, coins, tips, sauce, spice, tools, cards: self.roll_cards(rank) }
    }

    /// Three tools that a boss leaves behind.
    fn roll_signatures(&mut self) -> Vec<T> {
        let mut some: Vec<T> =
            T::of_tier(Tier::Signature).filter(|tool| !self.has(*tool)).collect();
        self.rng.shuffle(&mut some);
        some.truncate(3);
        some
    }

    fn roll_cards(&mut self, rank: Rank) -> Vec<DeckCard> {
        let count = if self.has(T::ReadingGlasses) { 4 } else { 3 };
        // Further into the house, more cards come with a spice.
        let spiced = match self.floor {
            _ if self.has(T::OldCookbook) => 100,
            Floor::Cellar => 0,
            Floor::Kitchen => 20,
            Floor::Hall | Floor::Hearth => 40,
        };
        let weights = match rank {
            Rank::Normal => [(Rarity::Common, 60), (Rarity::Uncommon, 34), (Rarity::Rare, 6)],
            Rank::Big => [(Rarity::Common, 40), (Rarity::Uncommon, 44), (Rarity::Rare, 16)],
            Rank::Boss => [(Rarity::Common, 0), (Rarity::Uncommon, 0), (Rarity::Rare, 1)],
        };
        let mut cards: Vec<DeckCard> = Vec::with_capacity(count);
        for _ in 0..count {
            let rarity = self.rng.weighted(&weights);
            let card = self.roll_card(rarity, &cards);
            let card = if self.rng.percent(spiced) { self.sprinkle(card) } else { card };
            cards.push(card);
        }
        cards
    }

    fn loot_mut(&mut self) -> Result<&mut Loot, Refusal> {
        match &mut self.stage {
            super::Stage::Loot(loot) => Ok(loot),
            _ => Err(Refusal::NotNow),
        }
    }

    pub(super) fn choose_loot(&mut self, choice: &Choice) -> Result<(), Refusal> {
        let loot = self.loot_mut()?;
        match *choice {
            Choice::TakeCard(place) => {
                let card = *loot.cards.get(place).ok_or(Refusal::NoSuchThing)?;
                loot.cards.clear();
                self.get_card(card);
            }
            Choice::Eat => {
                if loot.cards.is_empty() {
                    return Err(Refusal::NoSuchThing);
                }
                let health = self.meal().ok_or(Refusal::NotNow)?;
                self.loot_mut()?.cards.clear();
                self.heal(health);
            }
            Choice::TakeTool(place) => {
                let tool = *loot.tools.get(place).ok_or(Refusal::NoSuchThing)?;
                loot.tools.clear();
                self.get_tool(tool);
            }
            Choice::TakeSauce => {
                let sauce = loot.sauce.ok_or(Refusal::NoSuchThing)?;
                if !self.get_sauce(sauce) {
                    return Err(Refusal::NoRoom);
                }
                self.loot_mut()?.sauce = None;
            }
            Choice::TakeSpice => {
                let spice = loot.spice.ok_or(Refusal::NoSuchThing)?;
                return self.ask_for_card(Wish::Season(spice), 1, Source::Loot);
            }
            Choice::GoOn if loot.rank == Rank::Boss => self.next_floor(),
            Choice::GoOn => self.next_hour(),
            _ => return Err(Refusal::NotNow),
        }
        Ok(())
    }

    // The pantry

    /// Three different things.
    pub(super) fn fill_pantry(&mut self) -> Vec<Thing> {
        let card = self.roll_card(Rarity::Uncommon, &[]);
        let mut things = vec![
            Thing::Card(self.sprinkle(card)),
            Thing::Sauces(self.roll_sauce(), self.roll_sauce()),
            Thing::Spice(self.roll_spice()),
            Thing::Coins(self.rng.between(42, 52)),
        ];
        things.extend(self.roll_tool(Tier::Common, &[]).map(Thing::Tool));
        self.rng.shuffle(&mut things);
        things.truncate(3);
        things
    }

    pub(super) fn take_thing(&mut self, thing: Thing) {
        match thing {
            Thing::Tool(tool) => self.get_tool(tool),
            Thing::Card(card) => self.get_card(card),
            Thing::Sauces(one, two) => {
                self.get_sauce_or_coins(one);
                self.get_sauce_or_coins(two);
            }
            Thing::Coins(coins) => self.get_coins(coins),
            Thing::Spice(spice) => {
                if self.ask_for_card(Wish::Season(spice), 1, Source::Pantry).is_ok() {
                    return;
                }
            }
        }
        self.next_hour();
    }
}
