//! Getting things: random cards, tools, sauces and spices, and everything that a gift or a
//! story does.

use crate::content::cards::{CardId, Rarity, offers};
use crate::content::fates::Fate;
use crate::content::sauces::SauceId;
use crate::content::spices::Spice;
use crate::content::tools::{Tier, ToolId as T};
use crate::fight::DeckCard;

use super::{News, Run, Source, Wish};

/// Coins for a cook who has every tool already.
const NO_TOOL: i32 = 50;
/// Coins for a sauce that does not fit into the apron.
pub const NO_ROOM: i32 = 20;
/// Percent of cards that belong to the cook and not to the pantry.
const OWN: i32 = 80;

impl Run {
    // Small changes that the shell shows

    pub(super) fn heal(&mut self, health: i32) {
        let healed = health.min(self.max - self.health).max(0);
        self.health += healed;
        if healed > 0 {
            self.news.push(News::Health(healed));
        }
    }

    pub(super) fn get_coins(&mut self, coins: i32) {
        let coins = coins.max(-self.coins);
        self.coins += coins;
        self.tally.coins += coins.max(0);
        if coins != 0 {
            self.news.push(News::Coins(coins));
        }
    }

    pub(super) fn get_card(&mut self, card: DeckCard) {
        self.deck.push(card);
        self.news.push(News::Card(card));
    }

    pub(super) fn get_tool(&mut self, tool: T) {
        self.tools.push(tool);
        self.news.push(News::Tool(tool));
        match tool {
            T::PaperHat => self.get_max_health(8),
            T::SecondApron => self.sauces.extend([None; 2]),
            T::CandleStub => self.candle = true,
            _ => {}
        }
    }

    fn get_max_health(&mut self, health: i32) {
        self.max += health;
        self.health += health;
        self.news.push(News::MaxHealth(health));
    }

    /// Puts a sauce into the apron, if there is room.
    pub(super) fn get_sauce(&mut self, sauce: SauceId) -> bool {
        let Some(slot) = self.sauces.iter_mut().find(|slot| slot.is_none()) else {
            return false;
        };
        *slot = Some(sauce);
        self.news.push(News::Sauce(sauce));
        true
    }

    /// For sauces that nobody can put back: without room, somebody pays for them.
    pub(super) fn get_sauce_or_coins(&mut self, sauce: SauceId) {
        if !self.get_sauce(sauce) {
            self.get_coins(NO_ROOM);
            self.news.push(News::NoRoom(sauce));
        }
    }

    // Rolls

    /// A tool of this tier that the cook does not have, or one of another tier.
    pub(super) fn roll_tool(&mut self, tier: Tier, not: &[T]) -> Option<T> {
        [tier, Tier::Common, Tier::Uncommon, Tier::Rare].into_iter().find_map(|tier| {
            let new: Vec<T> = T::of_tier(tier)
                .filter(|tool| !self.tools.contains(tool) && !not.contains(tool))
                .collect();
            (!new.is_empty()).then(|| self.rng.pick(&new))
        })
    }

    pub(super) fn roll_sauce(&mut self) -> SauceId {
        let rarity =
            self.rng.weighted(&[(Rarity::Common, 65), (Rarity::Uncommon, 27), (Rarity::Rare, 8)]);
        let some: Vec<SauceId> =
            SauceId::ALL.iter().copied().filter(|sauce| sauce.def().rarity == rarity).collect();
        self.rng.pick(&some)
    }

    /// Spices that would do something on a card of the deck.
    pub(super) fn useful_spices(&self) -> Vec<Spice> {
        let useful = |spice: &Spice| self.deck.iter().any(|card| card.takes(*spice));
        Spice::ALL.into_iter().filter(useful).collect()
    }

    pub(super) fn roll_spice(&mut self) -> Spice {
        let useful = self.useful_spices();
        self.rng.pick(if useful.is_empty() { &Spice::ALL } else { &useful })
    }

    pub(super) fn roll_card(&mut self, rarity: Rarity, not: &[DeckCard]) -> DeckCard {
        let own = self.rng.percent(OWN);
        let all: Vec<CardId> =
            offers(self.cook, rarity).filter(|id| not.iter().all(|card| card.id != *id)).collect();
        let some: Vec<CardId> =
            all.iter().copied().filter(|id| id.def().cook.is_some() == own).collect();
        let id = self.rng.pick(if some.is_empty() { &all } else { &some });
        DeckCard::new(id)
    }

    /// Puts a random spice on a card.
    pub(super) fn sprinkle(&mut self, card: DeckCard) -> DeckCard {
        let some: Vec<Spice> = Spice::ALL.into_iter().filter(|spice| card.takes(*spice)).collect();
        if some.is_empty() {
            return card;
        }
        DeckCard { spice: Some(self.rng.pick(&some)), ..card }
    }

    // Gifts and stories

    pub(super) fn befall(&mut self, fates: &[Fate], source: Source) {
        for fate in fates {
            match *fate {
                Fate::Coins(coins) => self.get_coins(coins),
                Fate::Heal(percent) => self.heal(self.max * percent / 100),
                Fate::Hurt(health) => {
                    let lost = health.min(self.health - 1);
                    self.health -= lost;
                    self.news.push(News::Health(-lost));
                }
                Fate::MaxHealth(health) => self.get_max_health(health),
                Fate::Tool(tier) => match self.roll_tool(tier, &[]) {
                    Some(tool) => self.get_tool(tool),
                    None => self.get_coins(NO_TOOL),
                },
                Fate::Sauces(count) => {
                    for _ in 0..count {
                        let sauce = self.roll_sauce();
                        self.get_sauce_or_coins(sauce);
                    }
                }
                Fate::Card(id) => self.get_card(DeckCard::new(id)),
                Fate::RandomCard(rarity) => {
                    let card = self.roll_card(rarity, &[]);
                    self.get_card(card);
                }
                Fate::Shake(count) => self.shake(count),
                // The fight starts when the player has read the end of the story.
                Fate::Fight => {}
                Fate::Spice => {
                    let spice = self.roll_spice();
                    self.ask_if_possible(Wish::Season(spice), 1, source);
                }
                Fate::Remove(count) => self.ask_if_possible(Wish::Remove, count, source),
                Fate::Copy => self.ask_if_possible(Wish::Copy, 1, source),
            }
        }
    }

    /// Some random cards get a random spice.
    fn shake(&mut self, count: usize) {
        let mut plain: Vec<usize> = (0..self.deck.len())
            .filter(|place| Spice::ALL.iter().any(|spice| self.deck[*place].takes(*spice)))
            .collect();
        self.rng.shuffle(&mut plain);
        for place in plain.into_iter().take(count) {
            let card = self.sprinkle(self.deck[place]);
            self.deck[place] = card;
            self.news.push(News::Seasoned(card));
        }
    }
}
