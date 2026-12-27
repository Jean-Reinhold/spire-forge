//! Crumb's corner. Crumb sells what turned up and does not say where.

use serde::{Deserialize, Serialize};

use crate::content::cards::Rarity;
use crate::content::sauces::SauceId;
use crate::content::spices::Spice;
use crate::content::tools::{Tier, ToolId as T};
use crate::fight::DeckCard;

use super::{Choice, Refusal, Run, Source, Stage, Wish};

/// Coins for a spice.
const SPICE: i32 = 55;
/// Coins for the first card that Crumb takes, and how much more every other one costs.
const REMOVAL: (i32, i32) = (55, 20);
/// Percent of cards that come with a spice.
const SPICED: i32 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer<T> {
    pub what: T,
    /// Before the Loyalty Card.
    pub price: i32,
    pub sold: bool,
}

impl<T> Offer<T> {
    fn new(what: T, price: i32) -> Self {
        Self { what, price, sold: false }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shop {
    pub cards: Vec<Offer<DeckCard>>,
    pub tools: Vec<Offer<T>>,
    pub sauces: Vec<Offer<SauceId>>,
    pub spices: Vec<Offer<Spice>>,
    /// Crumb takes one card in every shop.
    pub removal: Offer<()>,
}

impl Run {
    /// What the cook really pays.
    pub fn price(&self, price: i32) -> i32 {
        if self.has(T::LoyaltyCard) { price * 3 / 4 } else { price }
    }

    /// A price that is up to a tenth higher or lower.
    fn about(&mut self, price: i32) -> i32 {
        self.rng.between(price * 9 / 10, price * 11 / 10)
    }

    pub(super) fn open_shop(&mut self) -> Shop {
        let mut cards: Vec<DeckCard> = Vec::new();
        for rarity in
            [Rarity::Common, Rarity::Common, Rarity::Uncommon, Rarity::Uncommon, Rarity::Rare]
        {
            let card = self.roll_card(rarity, &cards);
            cards.push(card);
        }
        let cards = cards
            .into_iter()
            .map(|card| {
                let price = match card.def().rarity {
                    Rarity::Common => 42,
                    Rarity::Uncommon => 65,
                    _ => 115,
                };
                let spiced = self.rng.percent(SPICED);
                let card = if spiced { self.sprinkle(card) } else { card };
                Offer::new(card, self.about(price) + if spiced { 15 } else { 0 })
            })
            .collect();
        let mut tools: Vec<Offer<T>> = Vec::new();
        for (tier, price) in [(Tier::Common, 115), (Tier::Uncommon, 155), (Tier::Rare, 200)] {
            let taken: Vec<T> = tools.iter().map(|offer| offer.what).collect();
            if let Some(tool) = self.roll_tool(tier, &taken) {
                tools.push(Offer::new(tool, self.about(price)));
            }
        }
        let sauces = (0..3)
            .map(|_| {
                let sauce = self.roll_sauce();
                let price = match sauce.def().rarity {
                    Rarity::Common => 36,
                    Rarity::Uncommon => 50,
                    _ => 70,
                };
                Offer::new(sauce, self.about(price))
            })
            .collect();
        let mut some = self.useful_spices();
        self.rng.shuffle(&mut some);
        some.truncate(2);
        let spices = some.into_iter().map(|spice| Offer::new(spice, self.about(SPICE))).collect();
        let removal = Offer::new((), REMOVAL.0 + REMOVAL.1 * self.removals);
        Shop { cards, tools, sauces, spices, removal }
    }

    fn shop_mut(&mut self) -> Result<&mut Shop, Refusal> {
        match &mut self.stage {
            Stage::Shop(shop) => Ok(shop),
            _ => Err(Refusal::NotNow),
        }
    }

    pub(super) fn choose_in_shop(&mut self, choice: &Choice) -> Result<(), Refusal> {
        let shop = self.shop_mut()?;
        match *choice {
            Choice::BuyCard(place) => {
                let card = offered(&shop.cards, place)?;
                self.pay(card.price)?;
                self.shop_mut()?.cards[place].sold = true;
                self.get_card(card.what);
            }
            Choice::BuyTool(place) => {
                let tool = offered(&shop.tools, place)?;
                self.pay(tool.price)?;
                self.shop_mut()?.tools[place].sold = true;
                self.get_tool(tool.what);
            }
            Choice::BuySauce(place) => {
                let sauce = offered(&shop.sauces, place)?;
                if self.sauces.iter().all(Option::is_some) {
                    return Err(Refusal::NoRoom);
                }
                self.pay(sauce.price)?;
                self.shop_mut()?.sauces[place].sold = true;
                self.get_sauce(sauce.what);
            }
            Choice::BuySpice(place) => {
                let spice = offered(&shop.spices, place)?;
                self.can_pay(spice.price)?;
                self.ask_for_card(Wish::Season(spice.what), 1, Source::ShopSpice(place))?;
            }
            Choice::BuyRemoval => {
                let removal = offered(std::slice::from_ref(&shop.removal), 0)?;
                self.can_pay(removal.price)?;
                self.ask_for_card(Wish::Remove, 1, Source::ShopRemoval)?;
            }
            Choice::GoOn => self.next_hour(),
            _ => return Err(Refusal::NotNow),
        }
        Ok(())
    }

    pub fn can_pay(&self, price: i32) -> Result<(), Refusal> {
        if self.price(price) <= self.coins { Ok(()) } else { Err(Refusal::TooExpensive) }
    }

    fn pay(&mut self, price: i32) -> Result<(), Refusal> {
        self.can_pay(price)?;
        self.get_coins(-self.price(price));
        Ok(())
    }

    // The cook pays for these when the card is chosen.

    pub(super) fn spice_is_sold(&mut self, place: usize) {
        let Ok(shop) = self.shop_mut() else { return };
        shop.spices[place].sold = true;
        let price = shop.spices[place].price;
        let _ = self.pay(price);
    }

    pub(super) fn removal_is_sold(&mut self) {
        let Ok(shop) = self.shop_mut() else { return };
        shop.removal.sold = true;
        let price = shop.removal.price;
        self.removals += 1;
        let _ = self.pay(price);
    }
}

fn offered<T: Copy>(offers: &[Offer<T>], place: usize) -> Result<Offer<T>, Refusal> {
    offers.get(place).filter(|offer| !offer.sold).copied().ok_or(Refusal::NoSuchThing)
}
