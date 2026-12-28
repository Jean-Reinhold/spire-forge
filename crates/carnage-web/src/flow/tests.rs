//! Players who press the buttons that the pages really have.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use carnage_core::content::tools::ToolId;
use carnage_core::rng::Rng;
use maud::Html;

use super::*;
use crate::save::{Settings, Shelf};
use crate::ui::{self, Moment};

mod paths;

/// The dish of this day is Luc's, as in `docs/model`.
const NOW: Now = Now { seed: 7, day: 20_814 };

/// The storage of a browser.
#[derive(Clone, Default)]
pub struct Drawer(Rc<RefCell<BTreeMap<String, String>>>);

impl Shelf for Drawer {
    fn get(&self, key: &str) -> Option<String> {
        self.0.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, text: &str) {
        self.0.borrow_mut().insert(key.into(), text.into());
    }

    fn remove(&self, key: &str) {
        self.0.borrow_mut().remove(key);
    }
}

/// The page as HTML: what lies below, and what lies on top.
fn pages(flow: &Flow) -> (String, Option<String>) {
    let moment = Moment { full_screen: Some(false), day: NOW.day, ..Moment::default() };
    let shown = ui::content(flow, &Settings::default(), moment);
    (shown.base.into_string(), shown.page.map(Html::into_string))
}

/// The commands of all buttons that are not switched off.
fn commands_in(html: &str) -> Vec<Command> {
    html.split("<button")
        .skip(1)
        .map(|rest| rest.split_once('>').expect("the tag of a button ends").0)
        .filter(|tag| !tag.contains(" disabled") && !tag.contains("aria-disabled=\"true\""))
        .map(|tag| {
            let (_, rest) = tag.split_once("data-do=\"").expect("a button does something");
            let (json, _) = rest.split_once('"').expect("the command ends");
            serde_json::from_str(&json.replace("&quot;", "\"")).expect("a button has a command")
        })
        .collect()
}

/// The buttons that react now.
fn buttons(flow: &Flow) -> Vec<Command> {
    let (base, page) = pages(flow);
    commands_in(&page.unwrap_or(base))
}

/// What a page is about, to see that a test came everywhere.
fn name_of(flow: &Flow) -> String {
    if let Some(page) = flow.page() {
        return format!("{page:?}");
    }
    let Some(run) = &flow.run else { return "Title".to_owned() };
    let stage = format!("{:?}", run.stage);
    let stage = stage.split(['(', ' ']).next().unwrap_or_default();
    format!("{stage}{}", if run.pick.is_some() { " pick" } else { "" })
}

/// Somebody who can take a lot, so that a random player comes far. A few odd tools show
/// whether every page knows their rules.
fn feed_well(flow: &mut Flow, rng: &mut Rng) {
    if let Some(run) = &mut flow.run {
        (run.health, run.max, run.coins) = (8_000, 9_000, run.coins.max(400));
        for _ in 0..3 {
            let tool = rng.pick(ToolId::ALL);
            if !run.tools.contains(&tool) {
                run.tools.push(tool);
            }
        }
        flow.vault.keep_run(run, flow.day);
    }
}

#[test]
fn every_button_does_something_on_every_page() {
    let mut seen = BTreeSet::new();
    for seed in 0..8 {
        let mut rng = Rng::new(seed);
        let mut flow = Flow::new(Vault::on(Drawer::default()));
        flow.order.cook = CookId::ALL[seed as usize % 4];
        flow.progress.runs = 1;
        for _ in 0..3_500 {
            seen.insert(name_of(&flow));
            let mut all = buttons(&flow);
            assert!(!all.is_empty(), "nothing to press on {}", name_of(&flow));
            // Nobody leaves all the time.
            if rng.percent(97) {
                all.retain(|command| {
                    !matches!(
                        command,
                        Command::GiveUp | Command::Leave | Command::Open(Page::Cooks)
                    ) || flow.run.is_none()
                });
            }
            let Some(command) = (!all.is_empty()).then(|| all.swap_remove(rng.below(all.len())))
            else {
                continue;
            };
            let news = flow.obey(command.clone(), Now { seed: seed + 100, ..NOW });
            flow.take_beats();
            let shell = matches!(command, Command::Flip(_) | Command::Fullscreen);
            // The second tap on a card says why it cannot be played.
            let asks = matches!(command, Command::Take(_));
            match news {
                News::Nothing => assert!(shell, "{command:?} does nothing on {}", name_of(&flow)),
                News::Refused(refusal) => {
                    assert!(asks, "{command:?} was offered and then refused: {refusal:?}");
                }
                _ => {}
            }
            if matches!(command, Command::Start | Command::Daily | Command::Again) {
                feed_well(&mut flow, &mut rng);
            }
        }
    }
    let wanted = [
        "Title",
        "Lunch",
        "Doors",
        "Fight",
        "Loot",
        "Stove",
        "Shop",
        "Pantry",
        "Story",
        "Over",
        "Stove pick",
        "Shop pick",
        "Cooks",
        "Dish",
        "Settings",
        "Help",
        "Deck",
        "House",
        "Menu",
        "Quit",
        "Book(Nights)",
        "Book(Cards)",
        "Book(Guests)",
        "Book(Tools)",
        "Pile(Draw)",
        "Pile(Discard)",
    ];
    let missing: Vec<&str> = wanted.into_iter().filter(|name| !seen.contains(*name)).collect();
    assert!(missing.is_empty(), "nobody came to {missing:?}");
}

#[test]
fn a_reload_changes_nothing() {
    for seed in 0..6 {
        let mut rng = Rng::new(seed);
        let drawer = Drawer::default();
        let mut flow = Flow::new(Vault::on(drawer.clone()));
        flow.obey(Command::Start, Now { seed, ..NOW });
        feed_well(&mut flow, &mut rng);
        for step in 0..900 {
            let mut all = buttons(&flow);
            all.retain(|command| {
                !matches!(command, Command::Open(_) | Command::GiveUp | Command::Leave)
            });
            let command = all.swap_remove(rng.below(all.len()));
            flow.obey(command, NOW);
            flow.take_beats();
            if flow.run.as_ref().is_some_and(Run::is_over) {
                break;
            }
            if step % 7 == 0 {
                flow.put_down();
                let mut again = Flow::new(Vault::on(drawer.clone()));
                assert_eq!(again.obey(Command::Continue, NOW), News::Stage);
                assert_eq!(pages(&again).0, pages(&flow).0, "seed {seed}, step {step}");
                flow = again;
            }
        }
    }
}

#[test]
fn a_run_counts_once_no_matter_how_it_ends() {
    let drawer = Drawer::default();
    let mut flow = Flow::new(Vault::on(drawer.clone()));
    flow.obey(Command::Start, NOW);
    flow.obey(Command::Leave, NOW);
    assert_eq!((flow.progress.runs, flow.vault.run().is_some()), (0, true));
    // Somebody else goes in, so the first one comes home.
    flow.obey(Command::Start, NOW);
    assert_eq!(flow.progress.runs, 1);
    flow.obey(Command::GiveUp, NOW);
    assert_eq!((flow.progress.runs, flow.vault.run().is_none()), (2, true));
    flow.obey(Command::Leave, NOW);
    let again = Flow::new(Vault::on(drawer));
    assert_eq!(again.progress.runs, 2);
}

#[test]
fn only_the_first_try_is_the_dish_of_the_day() {
    let mut flow = Flow::new(Vault::on(Drawer::default()));
    flow.obey(Command::Daily, NOW);
    assert_eq!(flow.day, Some(NOW.day));
    let first = flow.run.as_ref().map(|run| (run.cook, run.seed));
    // Whoever leaves and comes back is still in the first try.
    flow.obey(Command::Do(Choice::Gift(0)), NOW);
    let stage = flow.run.as_ref().map(|run| run.stage.clone());
    flow.obey(Command::Leave, NOW);
    flow.obey(Command::Daily, NOW);
    assert_eq!(flow.run.as_ref().map(|run| run.stage.clone()), stage);
    assert_eq!((flow.day, flow.progress.runs), (Some(NOW.day), 0));
    flow.obey(Command::GiveUp, NOW);
    flow.obey(Command::Leave, NOW);
    flow.obey(Command::Daily, Now { seed: 99, ..NOW });
    assert_eq!(flow.day, None);
    assert_eq!(flow.run.as_ref().map(|run| (run.cook, run.seed)), first);
    let tomorrow = Now { day: NOW.day + 1, ..NOW };
    flow.obey(Command::GiveUp, tomorrow);
    flow.obey(Command::Daily, tomorrow);
    assert_eq!(flow.day, Some(tomorrow.day));
}

#[test]
fn a_second_tap_plays_a_card_and_escape_puts_it_back() {
    let mut flow = Flow::new(Vault::on(Drawer::default()));
    flow.obey(Command::Start, NOW);
    while flow.fight().is_none() {
        let command = buttons(&flow).into_iter().find(|command| matches!(command, Command::Do(_)));
        flow.obey(command.expect("there is a way into a fight"), NOW);
    }
    let fight = flow.fight().expect("there is a fight");
    let lid =
        fight.hand.iter().find(|card| card.id == carnage_core::content::cards::CardId::PotLid);
    let grip = Grip::Card(lid.expect("Berta holds a lid").uid);
    assert_eq!(flow.obey(Command::Take(grip), NOW), News::Changed);
    assert_eq!(flow.way_out(), Command::Drop);
    flow.obey(Command::Drop, NOW);
    assert_eq!((flow.grip, flow.way_out()), (None, Command::Open(Page::Menu)));
    flow.obey(Command::Take(grip), NOW);
    assert_eq!(flow.obey(Command::Take(grip), NOW), News::Table);
    assert!(flow.fight().is_some_and(|fight| fight.body.block > 0));
    assert!(!flow.take_beats().is_empty() && flow.grip.is_none());
}
