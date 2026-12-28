//! The way through the house, from the lunch box to the last dinner.
//!
//! A [`Run`] is a state machine. Everything that the player decides is a [`Choice`], and the
//! browser, the bot and the tests all use the same ones. A run can be stored at any time. Of
//! a fight it stores only the seed and the acts, because the same acts give the same fight.

use std::iter::repeat_n;

use serde::{Deserialize, Serialize};

use crate::content::cards::{CardId, Kind};
use crate::content::cooks::CookId;
use crate::content::fates::{Fate, Gift};
use crate::content::guests::{Floor, GuestId, Rank};
use crate::content::sauces::SauceId;
use crate::content::spices::Spice;
use crate::content::stories::StoryId;
use crate::content::tools::ToolId as T;
use crate::fight::{self, Act, DeckCard, Exit, Fight, Mushrooms, Outcome, Setup};
use crate::rng::Rng;

mod finds;
mod house;
mod loot;
mod picks;
mod shop;

pub use finds::NO_ROOM;
pub use house::Room;
pub use loot::{Loot, Thing};
pub use picks::{Pick, Source, Wish};
pub use shop::{Offer, Shop};

/// Coins in the pocket at the start.
const PURSE: i32 = 60;
/// So many sauces fit into an apron.
const APRON: usize = 3;
/// Percent of the maximum health that the small stove heals.
const REST: i32 = 30;
/// Percent of the missing health that comes back between two floors, and with three stars or
/// more.
const STAIRS: (i32, i32) = (70, 50);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    /// The Mother has packed a lunch box, and one thing of it goes along.
    Lunch(Vec<Gift>),
    /// The house deals doors.
    Doors(Vec<Room>),
    Fight(Brawl),
    Loot(Loot),
    Stove(SmallStove),
    Shop(Shop),
    Pantry(Vec<Thing>),
    Story(Tale),
    Over(End),
}

/// A fight as it is stored.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Brawl {
    pub guests: Vec<GuestId>,
    pub rank: Rank,
    seed: u64,
    acts: Vec<Act>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmallStove {
    /// One of these can go on a card.
    pub spices: Vec<Spice>,
    pub used: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tale {
    pub id: StoryId,
    /// The answer, and which of its ends came true.
    pub end: Option<(usize, usize)>,
}

/// How a run ended.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct End {
    /// The fire is out, or it is full. Nothing when the cook fell.
    pub won: Option<Exit>,
    /// Who sat at the last table.
    pub guests: Vec<GuestId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Choice {
    Gift(usize),
    Door(usize),
    /// Something in the fight.
    Act(Act),

    // After a fight
    TakeCard(usize),
    Eat,
    TakeTool(usize),
    TakeSauce,
    TakeSpice,

    // At the small stove
    Rest,
    Season(usize),

    // In Crumb's corner
    BuyCard(usize),
    BuyTool(usize),
    BuySauce(usize),
    BuySpice(usize),
    /// Crumb takes a card off the hands of the cook.
    BuyRemoval,

    /// From the pantry.
    TakeThing(usize),
    /// To a story.
    Answer(usize),

    /// A card of the deck, for whatever was asked.
    Pick(usize),
    /// No card after all.
    Cancel,

    // Sauces outside of a fight
    Drink(usize),
    PourAway(usize),

    GoOn,
    GiveUp,
}

/// Why something does not work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotNow,
    NoSuchThing,
    TooExpensive,
    NoRoom,
    DoesNotFit,
    Fight(fight::Refusal),
}

impl Refusal {
    pub fn text(self) -> &'static str {
        match self {
            Self::NotNow => "Not now.",
            Self::NoSuchThing => "That is not there any more.",
            Self::TooExpensive => "Not enough coins.",
            Self::NoRoom => "Your apron is full. Use a sauce or pour one away.",
            Self::DoesNotFit => "That does nothing on this card.",
            Self::Fight(refusal) => refusal.text(),
        }
    }
}

/// Something that the last choice changed, for the shell to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    Coins(i32),
    Health(i32),
    MaxHealth(i32),
    Tool(T),
    Sauce(SauceId),
    /// This one did not fit into the apron, so there were coins for it.
    NoRoom(SauceId),
    Card(DeckCard),
    Seasoned(DeckCard),
    Removed(DeckCard),
}

/// Numbers for the last page of a run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub fights: i32,
    pub beaten: i32,
    pub fed: i32,
    pub turns: i32,
    /// Dishes that were served done, and dishes that were served burnt.
    pub done: i32,
    pub burnt: i32,
    /// Health that the cook lost in fights.
    pub lost: i32,
    pub coins: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run {
    pub cook: CookId,
    pub stars: u8,
    pub seed: u64,
    pub health: i32,
    pub max: i32,
    pub coins: i32,
    pub deck: Vec<DeckCard>,
    pub tools: Vec<T>,
    pub sauces: Vec<Option<SauceId>>,
    pub mushrooms: Mushrooms,
    /// The Candle Stub still works.
    pub candle: bool,

    pub floor: Floor,
    /// The hour on this floor. After the last one comes dinner.
    pub hour: u8,
    /// Rooms that the house can still deal on this floor.
    pub house: Vec<Room>,
    pub boss: GuestId,
    /// Stories that nobody has heard yet. The next one is the last.
    tales: Vec<StoryId>,
    /// Cards that Crumb took so far. Every one makes the next one more expensive.
    removals: i32,
    /// Percent for a sauce after the next fight.
    luck: i32,

    pub stage: Stage,
    /// The cook has to choose a card of the deck.
    pub pick: Option<Pick>,
    pub tally: Tally,

    #[serde(skip)]
    pub news: Vec<News>,
    #[serde(skip)]
    fight: Option<Box<Fight>>,
    rng: Rng,
}

impl Run {
    pub fn new(cook: CookId, stars: u8, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let def = cook.def();
        let mut deck: Vec<DeckCard> =
            def.deck.iter().flat_map(|(id, count)| repeat_n(DeckCard::new(*id), *count)).collect();
        if stars >= 5 {
            deck.extend([DeckCard::new(CardId::Soot); 2]);
        }
        let mut gifts = Gift::ALL.to_vec();
        rng.shuffle(&mut gifts);
        gifts.truncate(3);
        let mut tales = StoryId::ALL.to_vec();
        rng.shuffle(&mut tales);
        let mut run = Self {
            cook,
            stars,
            seed,
            health: def.health,
            max: def.health,
            coins: PURSE,
            deck,
            tools: vec![def.tool],
            sauces: vec![None; APRON],
            mushrooms: Mushrooms::new(&mut rng),
            candle: false,
            floor: Floor::Cellar,
            hour: 1,
            house: Vec::new(),
            boss: GuestId::Stockpot,
            tales,
            removals: 0,
            luck: 40,
            stage: Stage::Lunch(gifts),
            pick: None,
            tally: Tally::default(),
            news: Vec::new(),
            fight: None,
            rng,
        };
        run.enter_floor(Floor::Cellar);
        run
    }

    pub fn has(&self, tool: T) -> bool {
        self.tools.contains(&tool)
    }

    pub fn is_over(&self) -> bool {
        matches!(self.stage, Stage::Over(_))
    }

    // Choices

    pub fn choose(&mut self, choice: Choice) -> Result<(), Refusal> {
        self.news.clear();
        if self.is_over() {
            return Err(Refusal::NotNow);
        }
        if choice == Choice::GiveUp {
            self.give_up();
            return Ok(());
        }
        if self.pick.is_some() {
            return match choice {
                Choice::Pick(place) => self.pick_card(place),
                Choice::Cancel => self.cancel_pick(),
                Choice::Drink(place) => self.drink(place),
                Choice::PourAway(place) => self.pour_away(place),
                _ => Err(Refusal::NotNow),
            };
        }
        match (&self.stage, choice) {
            (Stage::Fight(_), Choice::Act(act)) => self.act(act),
            (Stage::Fight(_), Choice::GoOn) => self.leave_table(),
            (Stage::Fight(_), _) => Err(Refusal::NotNow),
            (_, Choice::Drink(place)) => self.drink(place),
            (_, Choice::PourAway(place)) => self.pour_away(place),
            (Stage::Lunch(gifts), Choice::Gift(place)) => {
                let gift = *gifts.get(place).ok_or(Refusal::NoSuchThing)?;
                self.befall(gift.def().does, Source::Lunch);
                if self.pick.is_none() {
                    self.deal();
                }
                Ok(())
            }
            (Stage::Doors(doors), Choice::Door(place)) => {
                let room = doors.get(place).cloned().ok_or(Refusal::NoSuchThing)?;
                self.enter(room);
                Ok(())
            }
            (Stage::Loot(_), choice) => self.choose_loot(&choice),
            (Stage::Stove(stove), choice) => {
                let stove = stove.clone();
                self.choose_at_stove(&stove, &choice)
            }
            (Stage::Shop(_), choice) => self.choose_in_shop(&choice),
            (Stage::Pantry(things), Choice::TakeThing(place)) => {
                let thing = *things.get(place).ok_or(Refusal::NoSuchThing)?;
                self.take_thing(thing);
                Ok(())
            }
            (Stage::Story(tale), choice) => self.choose_in_story(*tale, choice),
            _ => Err(Refusal::NotNow),
        }
    }

    fn give_up(&mut self) {
        let guests = match &self.stage {
            Stage::Fight(brawl) => brawl.guests.clone(),
            _ => Vec::new(),
        };
        self.fight = None;
        self.pick = None;
        self.stage = Stage::Over(End { won: None, guests });
    }

    // Fights

    /// The table, while there is a fight.
    pub fn fight(&self) -> Option<&Fight> {
        self.fight.as_deref()
    }

    pub fn fight_mut(&mut self) -> Option<&mut Fight> {
        self.fight.as_deref_mut()
    }

    fn start_fight(&mut self, guests: Vec<GuestId>, rank: Rank) {
        let seed = (u64::from(self.rng.next_u32()) << 32) | u64::from(self.rng.next_u32());
        let brawl = Brawl { guests, rank, seed, acts: Vec::new() };
        self.fight = Some(Box::new(self.set_table(&brawl)));
        self.stage = Stage::Fight(brawl);
    }

    fn set_table(&self, brawl: &Brawl) -> Fight {
        let setup = Setup {
            cook: self.cook,
            health: self.health,
            max: self.max,
            deck: &self.deck,
            tools: &self.tools,
            sauces: &self.sauces,
            guests: &brawl.guests,
            mushrooms: self.mushrooms,
            candle: self.candle,
            stars: self.stars,
        };
        Fight::new(&setup, Rng::new(brawl.seed))
    }

    /// Sets the table again after the run was loaded. If the rules have changed since then
    /// and an act does not fit any more, the fight starts from the beginning.
    pub fn restore(&mut self) {
        let Stage::Fight(brawl) = &self.stage else { return };
        let mut fight = self.set_table(brawl);
        let fits = brawl.acts.iter().all(|act| fight.act(act).is_ok());
        if !fits {
            fight = self.set_table(brawl);
            if let Stage::Fight(brawl) = &mut self.stage {
                brawl.acts.clear();
            }
        }
        self.fight = Some(Box::new(fight));
    }

    fn act(&mut self, act: Act) -> Result<(), Refusal> {
        let (Some(fight), Stage::Fight(brawl)) = (&mut self.fight, &mut self.stage) else {
            return Err(Refusal::NotNow);
        };
        fight.act(&act).map_err(Refusal::Fight)?;
        brawl.acts.push(act);
        Ok(())
    }

    /// The fight is over, and the cook takes everything back that it changed.
    fn leave_table(&mut self) -> Result<(), Refusal> {
        let outcome = self.fight().and_then(|fight| fight.outcome).ok_or(Refusal::NotNow)?;
        let (Some(fight), Stage::Fight(brawl)) = (self.fight.take(), &self.stage) else {
            return Err(Refusal::NotNow);
        };
        let (guests, rank) = (brawl.guests.clone(), brawl.rank);
        self.health = fight.body.health.max(0);
        self.sauces.clone_from(&fight.sauces);
        self.mushrooms = fight.mushrooms;
        self.candle = fight.candle;
        let left = |exit| fight.guests.iter().filter(|guest| guest.gone == Some(exit)).count();
        self.tally.fights += 1;
        self.tally.beaten += left(Exit::Beaten) as i32;
        self.tally.fed += left(Exit::Full) as i32;
        self.tally.turns += fight.turn as i32;
        self.tally.done += fight.score.done;
        self.tally.burnt += fight.score.burnt;
        self.tally.lost += fight.score.lost;
        let won = fight.guests.last().and_then(|guest| guest.gone);
        match outcome {
            Outcome::Lost => self.stage = Stage::Over(End { won: None, guests }),
            Outcome::Won if self.floor == Floor::Hearth && rank == Rank::Boss => {
                self.stage = Stage::Over(End { won, guests });
            }
            Outcome::Won => self.stage = Stage::Loot(self.roll_loot(rank, fight.coins)),
        }
        Ok(())
    }

    // Time

    fn next_hour(&mut self) {
        self.hour += 1;
        self.deal();
    }

    /// Between two floors, the cook sleeps on the stairs.
    fn next_floor(&mut self) {
        let Some(floor) = self.floor.next() else { return };
        self.heal(self.sleep());
        self.enter_floor(floor);
        self.deal();
    }

    /// Health that comes back on the stairs.
    pub fn sleep(&self) -> i32 {
        let percent = if self.stars >= 3 { STAIRS.1 } else { STAIRS.0 };
        (self.max - self.health) * percent / 100
    }

    // The small stove

    /// Health that the small stove gives back now. Nothing for somebody who is not hurt.
    pub fn rest(&self) -> i32 {
        (self.max * REST / 100).min(self.max - self.health)
    }

    /// There is a card in the deck for this.
    pub fn has_card_for(&self, wish: Wish) -> bool {
        self.deck.iter().any(|card| self.suits(wish, card))
    }

    fn choose_at_stove(&mut self, stove: &SmallStove, choice: &Choice) -> Result<(), Refusal> {
        match *choice {
            Choice::GoOn => {
                self.next_hour();
                Ok(())
            }
            Choice::Rest if !stove.used && self.rest() > 0 => {
                self.heal(self.rest());
                self.stove_is_used();
                Ok(())
            }
            Choice::Season(place) if !stove.used => {
                let spice = *stove.spices.get(place).ok_or(Refusal::NoSuchThing)?;
                self.ask_for_card(Wish::Season(spice), 1, Source::Stove)
            }
            _ => Err(Refusal::NotNow),
        }
    }

    fn stove_is_used(&mut self) {
        if let Stage::Stove(stove) = &mut self.stage {
            stove.used = true;
        }
    }

    // Stories

    fn choose_in_story(&mut self, tale: Tale, choice: Choice) -> Result<(), Refusal> {
        let def = tale.id.def();
        match (tale.end, choice) {
            (None, Choice::Answer(place)) => {
                let answer = def.answers.get(place).ok_or(Refusal::NoSuchThing)?;
                if answer.price() > self.coins {
                    return Err(Refusal::TooExpensive);
                }
                let ends: Vec<(usize, u32)> =
                    answer.ends.iter().map(|end| end.chance).enumerate().collect();
                let end = self.rng.weighted(&ends);
                self.stage = Stage::Story(Tale { end: Some((place, end)), ..tale });
                self.befall(answer.ends[end].does, Source::Story);
                Ok(())
            }
            (Some((answer, end)), Choice::GoOn) => {
                if def.answers[answer].ends[end].does.contains(&Fate::Fight) {
                    let group = self.rng.pick(self.floor.heavy());
                    self.start_fight(group.to_vec(), Rank::Normal);
                } else {
                    self.next_hour();
                }
                Ok(())
            }
            _ => Err(Refusal::NotNow),
        }
    }

    // Sauces outside of a fight

    /// Only sauces that heal work outside of a fight.
    pub fn can_drink(&self, place: usize) -> bool {
        let sauce = self.sauces.get(place).copied().flatten();
        sauce.is_some_and(|sauce| sauce.heals().is_some()) && self.health < self.max
    }

    fn drink(&mut self, place: usize) -> Result<(), Refusal> {
        let slot = self.sauces.get_mut(place).ok_or(Refusal::NoSuchThing)?;
        let health = slot.and_then(SauceId::heals).ok_or(Refusal::NotNow)?;
        *slot = None;
        self.heal(health);
        Ok(())
    }

    fn pour_away(&mut self, place: usize) -> Result<(), Refusal> {
        let slot = self.sauces.get_mut(place).ok_or(Refusal::NoSuchThing)?;
        slot.take().map(drop).ok_or(Refusal::NoSuchThing)
    }

    /// Every card of the deck that is not a mess.
    pub fn real_cards(&self) -> usize {
        self.deck.iter().filter(|card| card.def().kind != Kind::Mess).count()
    }
}
