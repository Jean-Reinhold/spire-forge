//! Takes every step of `docs/model/paths.txt` in the real game, with the buttons that its
//! pages really have.

use std::fmt::Write;

use carnage_core::content::fates::{Fate, Gift};
use carnage_core::content::guests::{Floor, Rank};
use carnage_core::content::sauces::SauceId;
use carnage_core::content::spices::Spice;
use carnage_core::content::stories::StoryId;
use carnage_core::fight::{Exit, Outcome};
use carnage_core::progress::Night;
use carnage_core::run::{End, Room, Tale, Thing};

use super::*;

const PATHS: &str = include_str!("../../../../../docs/model/paths.txt");

/// A player somewhere in the game.
struct Walk {
    drawer: Drawer,
    flow: Flow,
}

impl Walk {
    fn start() -> Self {
        let drawer = Drawer::default();
        Self { flow: Flow::new(Vault::on(drawer.clone())), drawer }
    }

    /// The same place, in a browser of its own.
    fn copy(&self) -> Self {
        let drawer = Drawer(Rc::new(RefCell::new(self.drawer.0.borrow().clone())));
        let flow = Flow {
            vault: Vault::on(drawer.clone()),
            progress: self.flow.progress.clone(),
            order: self.flow.order,
            run: self.flow.run.clone(),
            day: self.flow.day,
            unlocked: self.flow.unlocked.clone(),
            grip: self.flow.grip,
            marks: self.flow.marks.clone(),
            pages: self.flow.pages.clone(),
            beats: Vec::new(),
        };
        Self { drawer, flow }
    }

    // The state in the words of the model

    fn text(&self) -> String {
        let flow = &self.flow;
        let mut text = self.shown().to_owned();
        if flow.run.is_none() {
            let cook = flow.order.cook;
            text = text + " " + &name_of_cook(cook);
            text += word(flow.progress.is_locked(cook).is_some(), " locked");
        }
        text += word(matches!(flow.grip, Some(Grip::Sauce(_))), " holding");
        let run = flow.run.as_ref().map_or_else(|| "-".to_owned(), |run| words(run, flow.day));
        let saved = match flow.vault.run() {
            None => "-".to_owned(),
            Some(_) if self.is_stored() => "same".to_owned(),
            Some((saved, day)) => words(&saved, day),
        };
        let today = |night: &Night| night.day == Some(NOW.day);
        let tried = word(flow.progress.day.as_ref().is_some_and(today), " tried");
        format!("{text} | {run} | {saved} | {} over{tried}", flow.progress.runs)
    }

    fn shown(&self) -> &'static str {
        match (self.flow.page(), &self.flow.run) {
            (Some(Page::Cooks), _) => "cooks",
            (Some(Page::Dish), _) => "dish",
            (Some(Page::Settings), _) => "settings",
            (Some(Page::Help), _) => "help",
            (Some(Page::Book(_)), _) => "book",
            (Some(Page::Deck), _) => "deck",
            (Some(Page::Pile(_)), _) => "pile",
            (Some(Page::House), _) => "house",
            (Some(Page::Menu), _) => "menu",
            (Some(Page::Quit), _) => "quit",
            (None, None) => "title",
            (None, Some(run)) if run.pick.is_some() => "pick",
            (None, Some(run)) => stage(run),
        }
    }

    /// The storage has the run exactly as it is.
    fn is_stored(&self) -> bool {
        let json = |run: &Run| serde_json::to_string(run).expect("a run is plain data");
        match (&self.flow.run, self.flow.vault.run()) {
            (Some(run), Some((saved, day))) => json(run) == json(&saved) && day == self.flow.day,
            _ => false,
        }
    }

    // Buttons

    /// The buttons that react now, by their names in the model.
    fn buttons(&self) -> BTreeMap<&'static str, Vec<Command>> {
        let mut named = BTreeMap::<_, Vec<_>>::new();
        for command in buttons(&self.flow) {
            if let Some(name) = self.name_of(&command) {
                named.entry(name).or_default().push(command);
            }
        }
        named
    }

    /// The name in the model, or nothing for a button that changes nothing on the way.
    fn name_of(&self, command: &Command) -> Option<&'static str> {
        let at_table = self.flow.fight().is_some();
        Some(match command {
            Command::Open(page) => match page {
                Page::Cooks => "Open Cooks",
                Page::Dish => "Open Dish",
                Page::Settings => "Open Settings",
                Page::Help => "Open Help",
                Page::Book(_) => "Open Book",
                Page::Deck => "Open Deck",
                Page::Pile(_) => "Open Pile",
                Page::House => "Open House",
                Page::Menu => "Open Menu",
                Page::Quit => "Open Quit",
            },
            Command::Back => "Back",
            Command::Cook(CookId::Berta) => "Look berta",
            Command::Cook(CookId::Moss) => "Look moss",
            Command::Cook(CookId::Luc) => "Look luc",
            Command::Cook(CookId::Olli) => "Look olli",
            Command::Start => "Start",
            Command::Daily => "Daily",
            Command::Again => "Again",
            Command::Continue => "Continue",
            Command::GiveUp => "GiveUp",
            Command::Leave => "Leave",
            Command::Flip(_) | Command::Slide(..) | Command::Fullscreen => "Set",
            Command::Do(choice) => return self.name_of_choice(choice),

            // A sauce outside of a fight. The second tap on it drinks it, too.
            Command::Take(grip) if !at_table && self.flow.grip == Some(*grip) => "Drink",
            Command::Take(_) if !at_table => "Hold",
            Command::Use if !at_table => "Drink",
            Command::PourAway if !at_table => "PourAway",
            Command::Drop if !at_table => "Drop",

            // A fight is a single step of the model.
            Command::Take(_)
            | Command::Use
            | Command::PourAway
            | Command::Drop
            | Command::Guest(_)
            | Command::Burn
            | Command::Play(..)
            | Command::Stoke(_)
            | Command::Serve(..)
            | Command::EndTurn
            | Command::Mark(_)
            | Command::Answer => return None,

            Command::Stars(_) | Command::Understood(_) | Command::Touched => return None,
        })
    }

    fn name_of_choice(&self, choice: &Choice) -> Option<&'static str> {
        let stage = self.flow.run.as_ref().map(|run| &run.stage);
        Some(match (choice, stage?) {
            (Choice::Gift(place), Stage::Lunch(gifts)) => match gifts[*place] {
                Gift::LittlePackets => "GiftSauces",
                Gift::PinchOfSomething => "GiftSpice",
                _ => "Gift",
            },
            (Choice::Door(place), Stage::Doors(doors)) => match doors[*place] {
                Room::Guests(_) => "DoorGuests",
                Room::Big(_) => "DoorBig",
                Room::Stove => "DoorStove",
                Room::Shop => "DoorShop",
                Room::Pantry => "DoorPantry",
                Room::Story => "DoorStory",
                Room::Dinner(_) => "DoorDinner",
            },
            (Choice::TakeThing(place), Stage::Pantry(things)) => match things[*place] {
                Thing::Sauces(..) => "TakeSauces",
                Thing::Spice(_) => "TakeSpice",
                Thing::Tool(_) | Thing::Card(_) | Thing::Coins(_) => "TakeThing",
            },
            (Choice::Answer(place), Stage::Story(tale)) => match (tale.id, *place) {
                (StoryId::SmallLift, 0) => "AnswerCard",
                (StoryId::SmallLift, 1) => "AnswerSauces",
                (StoryId::SleepingGuest, 0) => "AnswerSleeper",
                _ => "Answer",
            },
            (Choice::TakeCard(_), _) => "TakeCard",
            (Choice::Eat, _) => "Eat",
            (Choice::TakeTool(_), _) => "TakeTool",
            (Choice::TakeSauce, _) => "TakeSauce",
            (Choice::TakeSpice, _) => "TakeSpice",
            (Choice::Rest, _) => "Rest",
            (Choice::Season(_), _) => "Season",
            (Choice::BuyCard(_) | Choice::BuyTool(_), _) => "Trade",
            (Choice::BuySauce(_), _) => "BuySauce",
            (Choice::BuySpice(_), _) => "BuySpice",
            (Choice::BuyRemoval, _) => "BuyRemoval",
            (Choice::Pick(_), _) => "PickCard",
            (Choice::Cancel, _) => "Cancel",
            (Choice::GoOn, _) => "GoOn",
            (choice, stage) => panic!("the model has no name for {choice:?} in {stage:?}"),
        })
    }

    // Steps

    /// Follows a command, as the shell does. `dice` says what falls.
    fn obey(&mut self, command: &Command, dice: &str) {
        let before = pages(&self.flow);
        let news = self.flow.obey(command.clone(), NOW);
        self.flow.take_beats();
        assert!(!matches!(news, News::Refused(_)), "{command:?} was offered and then refused");
        let seen = news != News::Nothing || pages(&self.flow) == before;
        assert!(seen, "{command:?} changes the page, and nobody draws it again");
        self.settle(dice);
    }

    /// Something that is not a button.
    fn happen(&mut self, step: &str) {
        match step {
            "Reload" => self.flow = Flow::new(Vault::on(self.drawer.clone())),
            "Escape" => self.obey(&self.flow.way_out(), ""),
            "Guests leave (beaten)" => self.end_fight(Some(Exit::Beaten)),
            "Guests leave (fed)" => self.end_fight(Some(Exit::Full)),
            "Cook falls" => self.end_fight(None),
            _ => panic!("nobody knows the step {step:?}"),
        }
    }

    /// Ends the fight from outside, because the model leaves open how it goes.
    fn end_fight(&mut self, exit: Option<Exit>) {
        let fight = self.flow.run.as_mut().and_then(Run::fight_mut).expect("there is a fight");
        fight.guests.iter_mut().for_each(|guest| guest.gone = exit);
        fight.outcome = Some(if exit.is_some() { Outcome::Won } else { Outcome::Lost });
        self.obey(&Command::Do(Choice::GoOn), "loot");
    }

    /// The dice fall as the model says. Whatever else the house rolls becomes something that
    /// the model knows, and the cook is always hurt and never poor.
    fn settle(&mut self, dice: &str) {
        // A run that the game forgot to store stays forgotten, so that the test sees it.
        let stored = self.is_stored();
        let Some(run) = &mut self.flow.run else { return };
        let (floor, hour) = (run.floor, run.hour);
        match &mut run.stage {
            Stage::Lunch(gifts) => {
                *gifts = vec![Gift::Envelope, Gift::LittlePackets, Gift::PinchOfSomething];
            }
            // In these hours, any door can be there. All others are the ones of the house.
            Stage::Doors(doors) if floor != Floor::Hearth && hour > 1 && hour <= floor.hours() => {
                let dinner = doors.iter().any(|door| matches!(door, Room::Dinner(_)));
                assert!(!doors.is_empty() && !dinner, "{doors:?} in hour {hour}");
                *doors = vec![
                    Room::Guests(floor.light()[0].to_vec()),
                    Room::Big(floor.big()[0].to_vec()),
                    Room::Stove,
                    Room::Shop,
                    Room::Pantry,
                    Room::Story,
                ];
            }
            Stage::Loot(loot) if dice == "loot" => {
                (loot.sauce, loot.spice) = (Some(SauceId::Gravy), Some(Spice::Butter));
                loot.tools.fill(ToolId::TeaTowel);
            }
            Stage::Shop(shop) => {
                shop.cards.iter_mut().for_each(|offer| offer.sold = false);
                shop.tools.iter_mut().for_each(|offer| {
                    (offer.what, offer.sold) = (ToolId::TeaTowel, false);
                });
                shop.sauces.iter_mut().for_each(|offer| offer.sold = false);
                shop.spices.iter_mut().for_each(|offer| {
                    (offer.what, offer.sold) = (Spice::Butter, false);
                });
                shop.removal.sold = false;
            }
            Stage::Pantry(things) => {
                *things = vec![
                    Thing::Coins(45),
                    Thing::Sauces(SauceId::Gravy, SauceId::Gravy),
                    Thing::Spice(Spice::Butter),
                ];
            }
            Stage::Story(tale) => match dice {
                "lift" => tale.id = StoryId::SmallLift,
                "sleeper" => tale.id = StoryId::SleepingGuest,
                "calm" => tale.end = Some((0, 0)),
                "fight" => tale.end = Some((0, 1)),
                _ => {}
            },
            _ => {}
        }
        (run.health, run.coins) = (run.max / 2, 10_000);
        run.sauces.iter_mut().flatten().for_each(|sauce| *sauce = SauceId::Gravy);
        if stored {
            self.flow.vault.keep_run(run, self.flow.day);
        }
    }
}

fn stage(run: &Run) -> &'static str {
    match &run.stage {
        Stage::Lunch(_) => "lunch",
        Stage::Doors(_) => "doors",
        Stage::Fight(_) => "fight",
        Stage::Loot(_) => "loot",
        Stage::Stove(_) => "stove",
        Stage::Shop(_) => "shop",
        Stage::Pantry(_) => "pantry",
        Stage::Story(tale) if tale.end.is_none() => "story",
        Stage::Story(_) => "told",
        Stage::Over(_) => "over",
    }
}

fn word(is: bool, word: &'static str) -> &'static str {
    if is { word } else { "" }
}

fn name_of_cook(cook: CookId) -> String {
    format!("{cook:?}").to_lowercase()
}

/// The run in the words of the model.
fn words(run: &Run, day: Option<u32>) -> String {
    let mut text = format!("{} {}/{} ", name_of_cook(run.cook), run.floor as u8 + 1, run.hour);
    text += stage(run);
    text += word(run.pick.is_some(), "?");
    let rank = match &run.stage {
        Stage::Fight(brawl) => Some(brawl.rank),
        Stage::Loot(loot) => Some(loot.rank),
        _ => None,
    };
    text += match rank {
        Some(Rank::Normal) => " normal",
        Some(Rank::Big) => " big",
        Some(Rank::Boss) => " boss",
        None => "",
    };
    // What still lies there, or what the story is about.
    match &run.stage {
        Stage::Loot(loot) => {
            text += word(!loot.cards.is_empty(), " card");
            text += word(loot.sauce.is_some(), " sauce");
            text += word(loot.spice.is_some(), " spice");
            text += word(!loot.tools.is_empty(), " tool");
        }
        Stage::Stove(stove) => text += word(!stove.used, " fire"),
        Stage::Story(Tale { id, end: None }) => {
            text += word(*id == StoryId::SmallLift, " lift");
            text += word(*id == StoryId::SleepingGuest, " sleeper");
        }
        Stage::Story(Tale { id, end: Some((answer, end)) }) => {
            let does = id.def().answers[*answer].ends[*end].does;
            text += word(does.contains(&Fate::Fight), " fight");
        }
        _ => {}
    }
    let sauces = run.sauces.iter().flatten().count().to_string();
    text += " ";
    text += match &run.stage {
        Stage::Over(End { won: None, .. }) => "no",
        Stage::Over(End { won: Some(Exit::Full), .. }) => "fed",
        Stage::Over(_) => "beaten",
        _ => &sauces,
    };
    text + word(day.is_some(), " today")
}

/// A line of the tree: how deep it is, the step, and the state after it.
struct Line {
    depth: usize,
    /// The button, and in brackets what the dice say.
    step: &'static str,
    text: &'static str,
}

impl Line {
    fn button(&self) -> &'static str {
        self.step.split_once(" (").map_or(self.step, |(button, _)| button)
    }

    fn dice(&self) -> &'static str {
        self.step.split_once(" (").map_or("", |(_, dice)| dice.trim_end_matches(')'))
    }

    /// No button of the page does this.
    fn happens(&self) -> bool {
        matches!(self.button(), "Reload" | "Escape" | "Guests leave" | "Cook falls")
    }
}

fn tree() -> Vec<Line> {
    PATHS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let bare = line.trim_start();
            let (step, text) = bare.split_once(": ").expect("a step and where it leads");
            Line { depth: line.len() - bare.len(), step, text }
        })
        .collect()
}

/// Compares the buttons of the page with the steps that the model has here.
fn compare_buttons(walk: &Walk, below: &[Line], depth: usize) -> Option<String> {
    let children = below.iter().take_while(|line| line.depth >= depth);
    let wanted: BTreeSet<&str> =
        children.filter(|line| line.depth == depth && !line.happens()).map(Line::button).collect();
    let there: BTreeSet<&str> = walk.buttons().into_keys().collect();
    // A place without steps below it is known from another path.
    let leaf = below.first().is_none_or(|line| line.depth < depth);
    (!leaf && wanted != there).then(|| {
        let missing: Vec<_> = wanted.difference(&there).collect();
        let extra: Vec<_> = there.difference(&wanted).collect();
        format!("the page lacks {missing:?}, and the model lacks {extra:?}")
    })
}

/// Differences between the game and the model. Of equal ones, it shows the one with the
/// shortest path.
#[derive(Default)]
struct Report(BTreeMap<String, Vec<(usize, String)>>);

impl Report {
    fn add(&mut self, path: &[&str], kind: &str, problem: &str) {
        let key = format!("{}: {kind}", path.last().unwrap_or(&"the start"));
        let text = format!("{}\n    {}", path.join(" > "), problem.replace('\n', "\n    "));
        self.0.entry(key).or_default().push((path.len(), text));
    }

    fn assert_empty(&self) {
        let mut text = String::new();
        for (key, all) in &self.0 {
            let shortest = all.iter().min().map_or("", |(_, text)| text);
            let _ = write!(text, "\n\n{key}, {} times:\n    {shortest}", all.len());
        }
        assert!(text.is_empty(), "the game leaves the model.{text}\n");
    }
}

#[test]
fn the_game_follows_every_path_of_the_model() {
    let lines = tree();
    assert!(lines.len() > 2_000, "the tree is there");
    // The places on the way to a line, one for each step.
    let mut way = vec![Walk::start()];
    let mut names: Vec<&str> = Vec::new();
    let mut report = Report::default();
    if let Some(problem) = compare_buttons(&way[0], &lines, 0) {
        report.add(&names, "buttons", &problem);
    }
    for (index, line) in lines.iter().enumerate() {
        way.truncate(line.depth + 1);
        names.truncate(line.depth);
        names.push(line.step);
        let here = &way[line.depth];
        let walks: Vec<Walk> = if line.happens() {
            let mut walk = here.copy();
            walk.happen(line.step);
            vec![walk]
        } else {
            let commands = here.buttons().remove(line.button()).unwrap_or_default();
            let press = |command: &Command| {
                let mut walk = here.copy();
                walk.obey(command, line.dice());
                walk
            };
            commands.iter().map(press).collect()
        };
        for text in walks.iter().map(Walk::text).filter(|text| text != line.text) {
            report.add(&names, "state", &format!("model: {}\ngame:  {text}", line.text));
        }
        // Go on even from a wrong place, so that one defect does not hide another.
        let Some(walk) = walks.into_iter().next() else {
            report.add(&names, "button", "the page does not have it");
            way.push(here.copy());
            continue;
        };
        if walk.text() == line.text
            && let Some(problem) = compare_buttons(&walk, &lines[index + 1..], line.depth + 1)
        {
            report.add(&names, "buttons after it", &problem);
        }
        way.push(walk);
    }
    report.assert_empty();
}
