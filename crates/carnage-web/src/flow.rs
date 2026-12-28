//! The way through the game: the open pages, the run, what the player holds, and what stays
//! when a run is over.
//!
//! Nothing here knows the browser, so a test takes every path that a player can take.
//! `docs/model` describes these paths and checks what holds on all of them.

use std::mem::{discriminant, take};

use carnage_core::content::cards::Pile;
use carnage_core::content::cooks::CookId;
use carnage_core::fight::{Act, Beat, Fight};
use carnage_core::progress::{Hint, Progress, Unlocked};
use carnage_core::run::{Choice, Refusal, Run, Stage};
use serde::{Deserialize, Serialize};

use crate::hints;
use crate::save::Vault;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tab {
    Nights,
    Cards,
    Guests,
    Tools,
}

/// A page that lies on top of the run or of the title.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Page {
    /// Who goes in, and with how many stars.
    Cooks,
    /// The dish of the day, before somebody goes in.
    Dish,
    Settings,
    Help,
    Book(Tab),
    Deck,
    /// A pile of the fight.
    Pile(Pile),
    /// The rooms that the house can still deal.
    House,
    /// The menu of a run.
    Menu,
    /// Asks before a run is thrown away.
    Quit,
}

/// What the player holds at the table. It waits for a second tap or for a guest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Grip {
    /// The number of a card in the hand.
    Card(u32),
    /// A burner.
    Dish(usize),
    /// A place in the apron.
    Sauce(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Switch {
    Muted,
    Calm,
    Fast,
    Hints,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Slider {
    Music,
    Effects,
}

/// Everything that a player can ask for with a button.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Command {
    Open(Page),
    Back,

    // Before a run
    Cook(CookId),
    Stars(u8),
    Start,
    /// The dish of the day: everybody gets the same one.
    Daily,
    /// The same cook with the same stars once more.
    Again,
    Continue,

    /// Anything that the run itself understands.
    Do(Choice),

    // At the table
    Take(Grip),
    Drop,
    /// Uses what the player holds, without a guest or with the only one.
    Use,
    Guest(usize),
    /// The held card goes into the fire.
    Burn,
    /// A card that was dragged to a guest, or just onto the table.
    Play(u32, Option<usize>),
    /// A card that was dragged into the fire.
    Stoke(u32),
    /// A dish that was dragged to a guest, or just onto the table.
    Serve(usize, Option<usize>),
    PourAway,
    EndTurn,
    /// Marks a card for the question on the table, or takes the mark away.
    Mark(usize),
    Answer,

    /// The Mother does not have to explain this again.
    Understood(Hint),

    /// Ends the run.
    GiveUp,
    /// Back to the title. The run waits.
    Leave,

    // For the shell
    Flip(Switch),
    Slide(Slider, f32),
    Fullscreen,
    /// The pointer or the focus came to a button.
    Touched,
}

/// Cook and stars of the next run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    pub cook: CookId,
    pub stars: u8,
}

/// What the flow needs from outside for a new run.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub seed: u64,
    /// Days since 1970.
    pub day: u32,
}

/// What a command changed. The shell turns it into picture and sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    Nothing,
    /// The same page shows something else.
    Changed,
    /// Another page is open, or none any more.
    Page,
    /// This page is closed, and the one below is back.
    Closed(Page),
    /// Something happened at the table. The beats say what.
    Table,
    /// The run goes on to its next stage.
    Stage,
    Refused(Refusal),
}

/// A place in the run. When it changes, there is a new page to look at.
type Place = (std::mem::Discriminant<Stage>, u8, u8, bool);

pub struct Flow {
    pub vault: Vault,
    pub progress: Progress,
    pub order: Order,
    pub run: Option<Run>,
    /// The day, if the run is the first try of a dish of the day.
    pub day: Option<u32>,
    /// What the last run opened.
    pub unlocked: Vec<Unlocked>,
    /// What the player holds.
    pub grip: Option<Grip>,
    /// Marked cards of the question on the table.
    pub marks: Vec<usize>,
    /// Open pages, the visible one last.
    pages: Vec<Page>,
    /// What happened at the table since the shell last asked.
    beats: Vec<Beat>,
}

/// Cook, stars and seed of a day.
pub fn dish_of(day: u32) -> (Order, u64) {
    let cook = CookId::ALL[day as usize % CookId::ALL.len()];
    let stars = (day / 4 % 3) as u8;
    (Order { cook, stars }, 0xD15_4000_0000 + u64::from(day))
}

impl Flow {
    pub fn new(vault: Vault) -> Self {
        Self {
            progress: vault.progress(),
            order: vault.order().unwrap_or(Order { cook: CookId::Berta, stars: 0 }),
            vault,
            run: None,
            day: None,
            unlocked: Vec::new(),
            grip: None,
            marks: Vec::new(),
            pages: Vec::new(),
            beats: Vec::new(),
        }
    }

    // What the player sees

    /// The page that lies on top.
    pub fn page(&self) -> Option<Page> {
        self.pages.last().copied()
    }

    /// The table, while there is a fight.
    pub fn fight(&self) -> Option<&Fight> {
        self.run.as_ref()?.fight()
    }

    /// The player can do something at the table.
    pub fn is_fighting(&self) -> bool {
        self.pages.is_empty() && self.fight().is_some()
    }

    /// What the Mother would like to explain now.
    pub fn hint(&self) -> Option<Hint> {
        let run = self.run.as_ref().filter(|_| self.pages.is_empty())?;
        hints::due(run).find(|hint| !self.progress.hints.contains(hint))
    }

    /// What Escape, Circle and Options do here.
    pub fn way_out(&self) -> Command {
        match self.run.as_ref().filter(|run| self.pages.is_empty() && !run.is_over()) {
            None => Command::Back,
            Some(_) if self.grip.is_some() => Command::Drop,
            Some(run) if run.pick.is_some_and(|pick| pick.can_cancel()) => {
                Command::Do(Choice::Cancel)
            }
            Some(_) => Command::Open(Page::Menu),
        }
    }

    /// What happened at the table since the last call.
    pub fn take_beats(&mut self) -> Vec<Beat> {
        take(&mut self.beats)
    }

    // What the player does

    pub fn obey(&mut self, command: Command, now: Now) -> News {
        match command {
            Command::Open(page) => self.open(page),
            Command::Back => self.back(),

            Command::Cook(cook) => {
                self.order.cook = cook;
                self.order.stars = self.order.stars.min(self.progress.stars(cook));
                self.vault.keep_order(self.order);
                News::Changed
            }
            Command::Stars(stars) => {
                self.order.stars = stars.min(self.progress.stars(self.order.cook));
                self.vault.keep_order(self.order);
                News::Changed
            }
            Command::Start => {
                if self.progress.is_locked(self.order.cook).is_some() {
                    return News::Nothing;
                }
                self.begin(self.order, now.seed, None)
            }
            Command::Daily => {
                // Today's dish waits already. A second one would count as the first try, too.
                if self.vault.run().is_some_and(|(_, day)| day == Some(now.day)) {
                    return self.go_on();
                }
                let (order, seed) = dish_of(now.day);
                // Only the first try of a day is written down as such.
                let first = self.progress.day.as_ref().is_none_or(|old| old.day != Some(now.day));
                self.begin(order, seed, first.then_some(now.day))
            }
            Command::Again => {
                let Some(run) = &self.run else { return News::Nothing };
                let order = Order { cook: run.cook, stars: run.stars };
                self.begin(order, now.seed, None)
            }
            Command::Continue => self.go_on(),

            Command::Do(choice) => self.choose(choice),
            Command::Take(grip) if self.grip == Some(grip) => self.use_grip(None),
            Command::Take(grip) => self.take(grip),
            Command::Drop => {
                self.grip = None;
                News::Changed
            }
            Command::Use => self.use_grip(None),
            Command::Guest(guest) => self.use_grip(Some(guest)),
            Command::Burn => match self.grip {
                Some(Grip::Card(uid)) => self.with_card(uid, Act::Stoke),
                _ => News::Nothing,
            },
            Command::Play(uid, guest) => self.throw(Grip::Card(uid), guest),
            Command::Serve(burner, guest) => self.throw(Grip::Dish(burner), guest),
            Command::Stoke(uid) => self.with_card(uid, Act::Stoke),
            Command::PourAway => match self.grip {
                Some(Grip::Sauce(place)) if self.fight().is_some() => {
                    self.choose(Choice::Act(Act::PourAway(place)))
                }
                Some(Grip::Sauce(place)) => self.choose(Choice::PourAway(place)),
                _ => News::Nothing,
            },
            Command::EndTurn => self.choose(Choice::Act(Act::EndTurn)),
            Command::Mark(place) => self.mark(place),
            Command::Answer => {
                let marks = self.marks.clone();
                self.choose(Choice::Act(Act::Choose(marks)))
            }

            Command::Understood(hint) => {
                self.progress.hints.insert(hint);
                self.vault.keep_progress(&self.progress);
                News::Changed
            }

            Command::GiveUp => {
                self.pages.clear();
                self.choose(Choice::GiveUp)
            }
            Command::Leave => {
                self.leave();
                News::Page
            }

            Command::Flip(_) | Command::Slide(..) | Command::Fullscreen | Command::Touched => {
                News::Nothing
            }
        }
    }

    /// The Mother explains everything from the beginning.
    pub fn forget_hints(&mut self) {
        self.progress.hints.clear();
        self.vault.keep_progress(&self.progress);
    }

    fn open(&mut self, page: Page) -> News {
        // Tabs replace each other. Other pages stack up.
        if matches!((self.page(), page), (Some(Page::Book(_)), Page::Book(_))) {
            self.pages.pop();
        }
        if page == Page::Cooks {
            self.leave();
        }
        self.pages.push(page);
        News::Page
    }

    fn back(&mut self) -> News {
        match self.pages.pop() {
            Some(Page::Book(_)) => News::Closed(Page::Book(Tab::Nights)),
            Some(page) => News::Closed(page),
            None => News::Nothing,
        }
    }

    // Runs

    fn begin(&mut self, order: Order, seed: u64, day: Option<u32>) -> News {
        // A run that waits in the storage ends here. It still counts.
        if let Some((mut old, day)) = self.vault.run() {
            let _ = old.choose(Choice::GiveUp);
            self.progress.finish(&old, day);
        }
        self.leave();
        self.day = day;
        self.unlocked.clear();
        self.run = Some(Run::new(order.cook, order.stars, seed));
        self.keep();
        News::Stage
    }

    fn go_on(&mut self) -> News {
        let Some((mut run, day)) = self.vault.run() else { return News::Nothing };
        run.restore();
        if let Some(fight) = run.fight_mut() {
            fight.watch();
        }
        self.leave();
        self.run = Some(run);
        self.day = day;
        self.unlocked.clear();
        News::Stage
    }

    /// The run is gone from memory, not from the storage.
    fn leave(&mut self) {
        self.run = None;
        self.pages.clear();
        self.beats.clear();
        self.put_down();
    }

    fn put_down(&mut self) {
        self.grip = None;
        self.marks.clear();
    }

    fn place(run: &Run) -> Place {
        (discriminant(&run.stage), run.floor as u8, run.hour, run.pick.is_some())
    }

    fn choose(&mut self, choice: Choice) -> News {
        let Some(run) = &mut self.run else { return News::Nothing };
        if run.is_over() {
            return News::Nothing;
        }
        let before = Self::place(run);
        let at_table = matches!(choice, Choice::Act(_));
        let hint = hints::due(run).find(|hint| !self.progress.hints.contains(hint));
        let followed = hint.filter(|hint| hints::is_followed(*hint, &choice));
        if let Err(refusal) = run.choose(choice) {
            return News::Refused(refusal);
        }
        self.progress.hints.extend(followed);
        if let Some(fight) = run.fight_mut() {
            fight.watch();
            self.beats.extend(fight.take_beats());
            // Nobody is left at the table, so there is nothing to wait for.
            if fight.outcome.is_some() {
                let _ = run.choose(Choice::GoOn);
            }
        }
        let changed = before != Self::place(run);
        self.put_down();
        self.keep();
        if changed {
            News::Stage
        } else if at_table {
            News::Table
        } else {
            News::Changed
        }
    }

    /// Stores the run and everything that is new in it. A run that is over goes into the book.
    fn keep(&mut self) {
        let Some(run) = &self.run else { return };
        if run.is_over() {
            self.unlocked = self.progress.finish(run, self.day);
            self.vault.forget_run();
        } else {
            self.progress.see(run);
            self.vault.keep_run(run, self.day);
        }
        self.vault.keep_progress(&self.progress);
    }

    // At the table

    fn take(&mut self, grip: Grip) -> News {
        let there = match (grip, self.fight()) {
            (Grip::Card(uid), Some(fight)) => fight.hand.iter().any(|card| card.uid == uid),
            (Grip::Dish(burner), Some(fight)) => {
                fight.stove.get(burner).is_some_and(|burner| burner.dish.is_some())
            }
            (Grip::Sauce(place), Some(fight)) => {
                fight.sauces.get(place).is_some_and(Option::is_some)
            }
            (Grip::Sauce(place), None) => {
                let sauces = self.run.as_ref().map(|run| &run.sauces);
                sauces.and_then(|sauces| *sauces.get(place)?).is_some()
            }
            _ => false,
        };
        let asked = self.fight().is_some_and(|fight| fight.ask.is_some());
        if !there || asked {
            return News::Nothing;
        }
        self.grip = Some(grip);
        News::Changed
    }

    fn with_card(&mut self, uid: u32, act: impl Fn(usize) -> Act) -> News {
        let place =
            self.fight().and_then(|fight| fight.hand.iter().position(|card| card.uid == uid));
        match place {
            Some(place) => self.choose(Choice::Act(act(place))),
            None => News::Nothing,
        }
    }

    /// Uses something at once. If it needs a guest and has none, the player holds it now.
    fn throw(&mut self, grip: Grip, guest: Option<usize>) -> News {
        self.grip = None;
        if self.take(grip) == News::Nothing {
            return News::Nothing;
        }
        self.use_grip(guest)
    }

    fn use_grip(&mut self, guest: Option<usize>) -> News {
        match self.grip {
            Some(Grip::Card(uid)) => self.with_card(uid, |place| Act::Play(place, guest)),
            Some(Grip::Dish(burner)) => self.choose(Choice::Act(Act::Serve(burner, guest))),
            Some(Grip::Sauce(place)) if self.fight().is_some() => {
                self.choose(Choice::Act(Act::Sauce(place, guest)))
            }
            Some(Grip::Sauce(place)) => self.choose(Choice::Drink(place)),
            None => News::Nothing,
        }
    }

    /// With only one card to choose, the first tap is the answer.
    fn mark(&mut self, place: usize) -> News {
        let Some(ask) = self.fight().and_then(|fight| fight.ask.as_ref()) else {
            return News::Nothing;
        };
        if place >= ask.choices.len() {
            return News::Nothing;
        }
        let (least, most) = (ask.least, ask.most);
        if (least, most) == (1, 1) {
            return self.choose(Choice::Act(Act::Choose(vec![place])));
        }
        if let Some(old) = self.marks.iter().position(|own| *own == place) {
            self.marks.remove(old);
        } else {
            if self.marks.len() >= most {
                self.marks.remove(0);
            }
            self.marks.push(place);
        }
        News::Changed
    }
}
