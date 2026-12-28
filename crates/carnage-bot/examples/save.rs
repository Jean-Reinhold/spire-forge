//! Lets the bot play until it comes to a page, and prints the run as the browser stores it.
//!
//! ```sh
//! cargo run --example save -- moss shop kitchen > shop.json
//! ```
//!
//! In the console of the browser, `localStorage.setItem("carnage.run", text)` loads it.

use std::process::ExitCode;

use carnage_bot::Bot;
use carnage_core::content::cooks::CookId;
use carnage_core::content::guests::{Floor, Rank};
use carnage_core::run::{Run, Stage};

const USAGE: &str = "save <berta|moss|luc|olli> \
<lunch|doors|fight|late|big|boss|loot|stove|shop|pantry|story|told|pick|won|lost> \
[cellar|kitchen|hall|hearth]";

/// So many runs are tried before the page counts as out of reach.
const TRIES: u64 = 400;

fn cook_of(name: &str) -> Option<CookId> {
    CookId::ALL.into_iter().find(|cook| format!("{cook:?}").eq_ignore_ascii_case(name))
}

fn floor_of(name: &str) -> Option<Floor> {
    [Floor::Cellar, Floor::Kitchen, Floor::Hall, Floor::Hearth]
        .into_iter()
        .find(|floor| format!("{floor:?}").eq_ignore_ascii_case(name))
}

fn is_there(run: &Run, page: &str) -> bool {
    if page == "pick" {
        return run.pick.is_some();
    }
    let turn = run.fight().map_or(0, |fight| fight.turn);
    match &run.stage {
        Stage::Lunch(_) => page == "lunch",
        Stage::Doors(_) => page == "doors",
        Stage::Fight(brawl) => match brawl.rank {
            Rank::Normal => (page == "fight" && turn == 1) || (page == "late" && turn == 4),
            Rank::Big => page == "big" && turn == 3,
            Rank::Boss => page == "boss" && turn == 3,
        },
        Stage::Loot(loot) => page == "loot" && loot.sauce.is_some(),
        Stage::Stove(_) => page == "stove",
        Stage::Shop(_) => page == "shop",
        Stage::Pantry(_) => page == "pantry",
        Stage::Story(tale) => page == if tale.end.is_some() { "told" } else { "story" },
        Stage::Over(end) => page == if end.won.is_some() { "won" } else { "lost" },
    }
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let (cook, page, floor) = match words.as_slice() {
        [cook, page] => (cook_of(cook), *page, Some(None)),
        [cook, page, floor] => (cook_of(cook), *page, floor_of(floor).map(Some)),
        _ => (None, "", None),
    };
    let (Some(cook), Some(floor)) = (cook, floor) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    for seed in 0..TRIES {
        let mut run = Run::new(cook, 0, seed);
        let mut bot = Bot::default();
        loop {
            if is_there(&run, page) && floor.is_none_or(|floor| run.floor == floor) {
                let run = serde_json::to_string(&run).expect("a run can be written");
                println!("{{\"day\":null,\"run\":{run}}}");
                return ExitCode::SUCCESS;
            }
            if run.is_over() {
                break;
            }
            let choice = bot.decide(&run);
            run.choose(choice).expect("the bot knows the rules");
        }
    }
    eprintln!("No run came to \"{page}\" in {TRIES} tries.");
    ExitCode::FAILURE
}
