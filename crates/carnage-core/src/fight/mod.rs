//! One fight: the cook, the guests, the cards, the stove and the rules that connect them.
//!
//! The player moves a fight with an [`Act`]. An act puts [`Step`]s into a queue, and the
//! fight works through them until the queue is empty or a card has a question. Reactions
//! go to the front of the queue, so they happen before the rest of a card.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::content::cards::{CardId, Do, Layer, Meaning, Pile};
use crate::content::cooks::CookId;
use crate::content::guests::{Deed, GuestId};
use crate::content::sauces::SauceId;
use crate::content::status::Status as S;
use crate::content::tools::ToolId as T;
use crate::rng::Rng;

mod ask;
mod body;
mod cake;
mod card;
mod cards;
mod damage;
mod effects;
mod event;
mod guest;
mod plates;
mod sign;
mod stove;
mod turn;

pub use ask::{Ask, Why};
pub use body::Body;
pub use card::{Card, DeckCard};
pub use event::{Event, Harm, Who};
pub use guest::{Exit, Guest, SEATS};
pub use sign::{Sign, Signs};
pub use stove::{Burner, Dish};

/// So many cards fit into a hand.
pub const HAND: usize = 9;
/// A cook draws until the hand has so many cards.
pub const HOLD: usize = 5;
/// Heat in every turn.
pub const HEAT: i32 = 3;
pub const BURNERS: usize = 2;
pub const MOST_BURNERS: usize = 4;
/// At so many plates, the pile falls.
pub const PILE: i32 = 10;
/// A cake cannot get higher than this.
pub const CAKE: usize = 12;
/// More damage for a hit on somebody who is Salted.
pub const SALT: i32 = 3;
/// After so many turns, the guests lose their patience and get angrier in every turn.
pub const PATIENCE: u32 = 15;
/// Coins that a guest leaves on top when it was full.
pub const TIP: i32 = 4;

/// What the four mushrooms do in this run, and which of them the cook knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mushrooms {
    pub meaning: [Meaning; 4],
    pub known: [bool; 4],
}

impl Mushrooms {
    pub fn new(rng: &mut Rng) -> Self {
        let mut meaning = Meaning::ALL;
        rng.shuffle(&mut meaning);
        Self { meaning, known: [false; 4] }
    }
}

/// What a cook brings to a fight.
pub struct Setup<'a> {
    pub cook: CookId,
    pub health: i32,
    pub max: i32,
    pub deck: &'a [DeckCard],
    pub tools: &'a [T],
    pub sauces: &'a [Option<SauceId>],
    pub guests: &'a [GuestId],
    pub mushrooms: Mushrooms,
    /// The Candle Stub still works.
    pub candle: bool,
    /// How hard the run is.
    pub stars: u8,
}

/// What the player does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    /// A place in the hand, and the guest for cards that aim.
    Play(usize, Option<usize>),
    /// A burner, and the guest for dishes that aim.
    Serve(usize, Option<usize>),
    /// A place in the hand. The card goes into the fire.
    Stoke(usize),
    Sauce(usize, Option<usize>),
    PourAway(usize),
    EndTurn,
    /// The answer to a question: places in its list.
    Choose(Vec<usize>),
}

/// Why something does not work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NoSuchThing,
    NotNow,
    TooExpensive,
    CannotBePlayed,
    NeedsTarget,
    NoBurner,
    FireIsFull,
    NoFire,
}

impl Refusal {
    pub fn text(self) -> &'static str {
        match self {
            Self::NoSuchThing => "That is not there any more.",
            Self::NotNow => "Not now.",
            Self::TooExpensive => "Not enough Heat.",
            Self::CannotBePlayed => "This card cannot be played. Put it into the fire.",
            Self::NeedsTarget => "Choose a guest.",
            Self::NoBurner => "Every burner is taken. Serve something first.",
            Self::FireIsFull => "The fire has enough for this turn.",
            Self::NoFire => "The Big Stove does not need your help.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Won,
    Lost,
}

/// Counters of one turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub cards: i32,
    pub attacks: i32,
    pub hits: i32,
    pub stokes: i32,
    /// A Pilot Light makes the next dish free.
    pub pilot: bool,
}

/// Numbers for the last page of a run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    /// Dishes that were served done, and dishes that were served burnt.
    pub done: i32,
    pub burnt: i32,
    /// Health that the cook lost.
    pub lost: i32,
}

/// Whom a hit or a dish looks for.
#[derive(Clone, Copy, Debug)]
enum Aim {
    /// This guest, or the one next to it when it has left in the meantime.
    Near(usize),
    /// This guest and nobody else.
    Only(usize),
    Random,
}

/// What an effect knows about the card that it belongs to.
#[derive(Clone, Copy, Debug, Default)]
struct Ctx {
    card: Option<Card>,
    target: Option<usize>,
    /// It is a dish, and it was done.
    done: bool,
}

/// One thing that happens.
#[derive(Clone, Copy, Debug)]
enum Step {
    Do(&'static Do, Ctx),
    /// What the spice adds when a card has done its work.
    Season(Ctx),
    /// The played card leaves the table.
    Settle(Card),
    /// A served dish goes to the discard pile, or back into the hand.
    Clear(Card, bool),
    /// One hit of the cook: whom, the damage, and how often Edge counts.
    Strike(Aim, i32, i32),
    /// Food: for whom, how much, and whether it is a dish that is done.
    Feed(Aim, i32, bool),
    SpendEdge,
    ServeLayer(Layer, i32, Option<usize>, bool),
    Draw(i32),
    Heat(i32),
    Block(Who, i32),
    Heal(Who, i32),
    Give(Who, S, i32),
    /// Damage that is not a hit.
    Splash(Who, i32),
    SplashRandom(i32),
    Forage(i32),
    Layer(Layer),
    Plates(i32),
    PileFalls,
    Make(CardId, Pile),
    // Turns
    BeginTurn,
    DrawUp,
    Habits,
    EndTurn,
    CookEnds,
    GuestActs(usize),
    GuestMoves(usize),
    Deed(usize, &'static Deed),
    Bite(usize, i32),
    Advance(usize),
    GuestEnds(usize),
    RoundEnds,
}

/// One moment of the fight for the shell: what happened, and how the table looks then.
#[derive(Clone, Debug)]
pub struct Beat {
    pub events: Vec<Event>,
    pub table: Box<Fight>,
}

#[derive(Clone, Debug)]
pub struct Fight {
    pub cook: CookId,
    pub body: Body,
    pub guests: Vec<Guest>,
    pub stars: u8,

    pub hand: Vec<Card>,
    /// The top card is the last one.
    pub draw: Vec<Card>,
    pub discard: Vec<Card>,
    pub gone: Vec<Card>,
    /// The card that is being played.
    pub table: Option<Card>,

    pub heat: i32,
    pub stove: Vec<Burner>,
    /// From the bottom to the top.
    pub cake: Vec<Layer>,
    pub plates: i32,
    pub mushrooms: Mushrooms,
    pub tools: Vec<T>,
    pub sauces: Vec<Option<SauceId>>,
    pub candle: bool,

    pub turn: u32,
    pub tally: Tally,
    /// Dishes that went on the stove in this fight.
    dishes: i32,
    pub score: Score,
    /// The Doggy Bag was used.
    bagged: bool,
    /// Bites that hurt.
    bites: i32,
    /// More damage for the first hit of the played card.
    extra: i32,
    /// The played card made a guest leave.
    somebody_left: bool,
    players_turn: bool,

    /// Tips and coins from cards.
    pub coins: i32,
    pub outcome: Option<Outcome>,
    pub ask: Option<Ask>,

    queue: VecDeque<Step>,
    rng: Rng,
    guest_rng: Rng,
    next_uid: u32,
    /// Who hit how hard in the last turn of the guests.
    felt: Vec<(usize, i32)>,
    /// This is a copy that only finds out what the guests would do.
    rehearsal: bool,
    /// Somebody watches, so the fight remembers what happens.
    watched: bool,
    events: Vec<Event>,
    beats: Vec<Beat>,
}

impl Fight {
    /// Sets the table. The first turn begins at once.
    pub fn new(setup: &Setup, mut rng: Rng) -> Self {
        let guest_rng = rng.fork();
        let mut fight = Self {
            cook: setup.cook,
            body: Body::new(setup.health, setup.max),
            guests: Vec::new(),
            stars: setup.stars,
            hand: Vec::new(),
            draw: Vec::new(),
            discard: Vec::new(),
            gone: Vec::new(),
            table: None,
            heat: 0,
            stove: Vec::new(),
            cake: Vec::new(),
            plates: 0,
            mushrooms: setup.mushrooms,
            tools: setup.tools.to_vec(),
            sauces: setup.sauces.to_vec(),
            candle: setup.candle,
            turn: 0,
            tally: Tally::default(),
            dishes: 0,
            score: Score::default(),
            bagged: false,
            bites: 0,
            extra: 0,
            somebody_left: false,
            players_turn: false,
            coins: 0,
            outcome: None,
            ask: None,
            queue: VecDeque::new(),
            rng,
            guest_rng,
            next_uid: 0,
            felt: Vec::new(),
            rehearsal: false,
            watched: false,
            events: Vec::new(),
            beats: Vec::new(),
        };
        fight.begin(setup);
        fight
    }

    /// From now on, the fight remembers what happens for the shell.
    pub fn watch(&mut self) {
        self.watched = true;
    }

    /// Everything since the last call.
    pub fn take_beats(&mut self) -> Vec<Beat> {
        self.cut_beat();
        std::mem::take(&mut self.beats)
    }

    pub fn act(&mut self, act: &Act) -> Result<(), Refusal> {
        if self.outcome.is_some() {
            return Err(Refusal::NotNow);
        }
        match (act, self.ask.is_some()) {
            (Act::Choose(places), true) => self.answer(places)?,
            (Act::Choose(_), false) | (_, true) => return Err(Refusal::NotNow),
            (Act::Play(place, target), _) => self.play(*place, *target)?,
            (Act::Serve(burner, target), _) => self.serve(*burner, *target)?,
            (Act::Stoke(place), _) => self.stoke(*place)?,
            (Act::Sauce(place, target), _) => self.pour(*place, *target)?,
            (Act::PourAway(place), _) => {
                let sauce = self.sauces.get_mut(*place).ok_or(Refusal::NoSuchThing)?;
                sauce.take().ok_or(Refusal::NoSuchThing)?;
            }
            (Act::EndTurn, _) => self.later(Step::EndTurn),
        }
        self.run();
        Ok(())
    }

    /// Works until there is nothing left to do, or a question to answer.
    fn run(&mut self) {
        while self.ask.is_none() && self.outcome.is_none() {
            let Some(step) = self.queue.pop_front() else { break };
            self.resolve(step);
            self.check_end();
            self.cut_beat();
        }
    }

    fn resolve(&mut self, step: Step) {
        match step {
            Step::Do(effect, ctx) => self.effect(effect, ctx),
            Step::Season(ctx) => self.season(ctx),
            Step::Settle(card) => self.settle(card),
            Step::Clear(card, back) => self.clear(card, back),
            Step::Strike(aim, base, edges) => self.strike(aim, base, edges),
            Step::Feed(aim, food, done) => self.feed(aim, food, done),
            Step::SpendEdge => {
                self.ends(S::Edge);
            }
            Step::ServeLayer(layer, value, target, all) => {
                self.serve_layer(layer, value, target, all);
            }
            Step::Draw(count) => self.draw_cards(count),
            Step::Heat(amount) => self.get_heat(amount),
            Step::Block(who, amount) => self.get_block(who, amount),
            Step::Heal(who, amount) => self.heal(who, amount),
            Step::Give(who, status, amount) => self.give(who, status, amount),
            Step::Splash(who, amount) => self.splash(who, amount),
            Step::SplashRandom(amount) => {
                if let Some(guest) = self.random_guest() {
                    self.splash(Who::Guest(guest), amount);
                }
            }
            Step::Forage(count) => self.forage(count),
            Step::Layer(layer) => self.add_layer(layer),
            Step::Plates(count) => self.get_plates(count),
            Step::PileFalls => self.pile_falls(),
            Step::Make(id, pile) => self.make(id, pile),
            Step::BeginTurn => self.begin_turn(),
            Step::DrawUp => self.draw_up(),
            Step::Habits => self.habits(),
            Step::EndTurn => self.end_turn(),
            Step::CookEnds => self.cook_ends(),
            Step::GuestActs(guest) => self.guest_acts(guest),
            Step::GuestMoves(guest) => self.guest_moves(guest),
            Step::Deed(guest, deed) => self.deed(guest, deed),
            Step::Bite(guest, base) => self.bite(guest, base),
            Step::Advance(guest) => self.advance(guest),
            Step::GuestEnds(guest) => self.guest_ends(guest),
            Step::RoundEnds if self.rehearsal => self.queue.clear(),
            Step::RoundEnds => self.later(Step::BeginTurn),
        }
    }

    /// Puts a step at the end of the queue.
    fn later(&mut self, step: Step) {
        self.queue.push_back(step);
    }

    /// Puts steps before everything else, in their order.
    fn first(&mut self, steps: impl IntoIterator<Item = Step, IntoIter: DoubleEndedIterator>) {
        for step in steps.into_iter().rev() {
            self.queue.push_front(step);
        }
    }

    // Reports for the shell

    fn tell(&mut self, event: Event) {
        if self.watched {
            self.events.push(event);
        }
    }

    /// Ends the current beat, if anything happened in it.
    fn cut_beat(&mut self) {
        if self.events.is_empty() {
            return;
        }
        let events = std::mem::take(&mut self.events);
        let beats = std::mem::take(&mut self.beats);
        let mut table = Box::new(self.clone());
        table.watched = false;
        self.beats = beats;
        self.beats.push(Beat { events, table });
    }

    // Looking at the table

    pub fn has(&self, tool: T) -> bool {
        self.tools.contains(&tool)
    }

    /// Whether the tool is there. Then the shell hears that it works.
    fn uses(&mut self, tool: T) -> bool {
        let there = self.has(tool);
        if there {
            self.tell(Event::ToolWorks(tool));
        }
        there
    }

    pub fn body_of(&self, who: Who) -> &Body {
        match who {
            Who::Cook => &self.body,
            Who::Guest(guest) => &self.guests[guest].body,
        }
    }

    fn body_mut(&mut self, who: Who) -> &mut Body {
        match who {
            Who::Cook => &mut self.body,
            Who::Guest(guest) => &mut self.guests[guest].body,
        }
    }

    pub fn is_here(&self, guest: usize) -> bool {
        self.guests.get(guest).is_some_and(|guest| guest.gone.is_none())
    }

    /// Guests that are still at the table.
    pub fn present(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        (0..self.guests.len()).filter(|guest| self.is_here(*guest))
    }

    fn random_guest(&mut self) -> Option<usize> {
        let present: Vec<usize> = self.present().collect();
        (!present.is_empty()).then(|| self.rng.pick(&present))
    }

    /// The target, or the guest next to it when the target has left in the meantime.
    fn stand_in(&self, target: usize) -> Option<usize> {
        self.present().min_by_key(|guest| guest.abs_diff(target))
    }

    /// True while the player can act.
    pub fn is_players_turn(&self) -> bool {
        self.players_turn && self.outcome.is_none() && self.ask.is_none() && self.queue.is_empty()
    }

    fn check_end(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        if self.body.health <= 0 {
            self.outcome = Some(Outcome::Lost);
            self.tell(Event::CookDown);
        } else if self.present().next().is_none() {
            self.outcome = Some(Outcome::Won);
            self.tell(Event::Won);
        } else {
            return;
        }
        self.queue.clear();
        self.ask = None;
    }
}
