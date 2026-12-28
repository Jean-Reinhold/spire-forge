//! Writes the tables of the game as Markdown for `docs/reference.md`. The texts and numbers
//! come from the tables that the game uses, and a test compares the file with them, so the
//! page cannot go out of date.

use std::fmt::{Debug, Write};

use carnage_core::content::cards::{CardId, Cost, Kind, Meaning, NEVER, Rarity, State};
use carnage_core::content::cooks::CookId;
use carnage_core::content::guests::{Deed, Floor, GuestId, Move, Rank};
use carnage_core::content::sauces::SauceId;
use carnage_core::content::spices::Spice;
use carnage_core::content::stars::{self, MOST_STARS};
use carnage_core::content::tools::{Tier, ToolId};
use carnage_core::content::words::WORDS;
use carnage_core::fight::Card;
use carnage_core::progress::Progress;
use carnage_core::text::{self, plain};

/// A line of Markdown. Writing to a string cannot fail.
macro_rules! line {
    ($text:expr, $($part:tt)*) => { let _ = writeln!($text, $($part)*); };
}

/// The whole page.
pub fn reference() -> String {
    let mut text = String::from(
        "# Reference\n\n\
         Every card, tool and guest of the game. This page is written by `cargo reference` from\n\
         the tables in [`crates/carnage-core/src/content`](../crates/carnage-core/src/content).\n\
         Do not change it by hand.\n\n\
         [Cooks](#cooks) · [Words](#words) · [Cards](#cards) · [Spices](#spices) ·\n\
         [Tools](#tools) · [Sauces](#sauces) · [Guests](#guests) · [Stars](#stars)\n",
    );
    cooks(&mut text);
    words(&mut text);
    cards(&mut text);
    spices(&mut text);
    tools(&mut text);
    sauces(&mut text);
    guests(&mut text);
    all_stars(&mut text);
    text
}

/// `KitchenKnife` as `kitchen-knife`, the name of its drawing.
fn slug(id: impl Debug) -> String {
    let mut name = String::new();
    for letter in format!("{id:?}").chars() {
        if letter.is_uppercase() && !name.is_empty() {
            name.push('-');
        }
        name.extend(letter.to_lowercase());
    }
    name
}

fn picture(folder: &str, id: impl Debug, width: u32) -> String {
    format!("<img src=\"../assets/{folder}/{}.svg\" width=\"{width}\" alt=\"\">", slug(id))
}

/// The head of a table. The first column is for pictures. GitHub shrinks them to the width of
/// their column, and spaces that do not break keep it open.
fn head(text: &mut String, width: usize, columns: &[&str]) {
    line!(text, "| {} | {} |", "&nbsp;".repeat(width / 4), columns.join(" | "));
    line!(text, "| --- |{}", " --- |".repeat(columns.len()));
}

fn cooks(text: &mut String) {
    line!(text, "\n## Cooks\n");
    head(text, 88, &["Cook", "Health", "Starts with", "Opens"]);
    for cook in CookId::ALL {
        let def = cook.def();
        let deck: Vec<String> =
            def.deck.iter().map(|(card, count)| format!("{count} × {}", card.def().name)).collect();
        let opens = Progress::default().is_locked(cook).unwrap_or("From the start.");
        line!(
            text,
            "| {} | **{}**, {}<br>{} | {} | {}<br>{} | {opens} |",
            picture("cooks", cook, 88),
            def.name,
            def.trade,
            def.style,
            def.health,
            def.tool.def().name,
            deck.join(", "),
        );
    }
}

fn words(text: &mut String) {
    line!(text, "\n## Words\n");
    line!(text, "| Word | What it means |\n| --- | --- |");
    for (word, meaning) in WORDS {
        line!(text, "| **{word}** | {meaning} |");
    }
}

fn rarity(rarity: Rarity) -> &'static str {
    match rarity {
        Rarity::Basic => "Starting deck",
        Rarity::Common => "Common",
        Rarity::Uncommon => "Uncommon",
        Rarity::Rare => "Rare",
        Rarity::Special => "From cards and stories",
    }
}

fn card_text(id: CardId) -> String {
    let card = Card::new(0, id, None);
    let mut parts = Vec::new();
    if let Some(dish) = &id.def().dish {
        let say = |state| plain(&text::dish(&card, state, None));
        if dish.portions > 1 {
            parts.push(format!("{} portions.", dish.portions));
        }
        parts.push(format!("Raw: {}", say(State::Raw)));
        parts.push(format!("Done in {}: {}", dish.ready, say(State::Done)));
        parts.push(if dish.burns == NEVER {
            "Never burns.".to_owned()
        } else {
            format!("Burnt in {}: {}", dish.burns, say(State::Burnt))
        });
    }
    let own = plain(&text::card(&card, None));
    if !own.is_empty() {
        parts.push(own);
    }
    parts.join("<br>")
}

fn table_of_cards(text: &mut String, title: &str, about: &str, fits: impl Fn(CardId) -> bool) {
    let mut some: Vec<CardId> = CardId::all().filter(|id| fits(*id)).collect();
    some.sort_by_key(|id| (id.def().rarity, id.def().kind));
    line!(text, "\n### {title}\n\n{about}\n");
    head(text, 80, &["Card", "Heat", "Kind", "What it does"]);
    for id in some {
        let def = id.def();
        let cost = match def.cost {
            Cost::Heat(heat) => heat.to_string(),
            Cost::None => "–".to_owned(),
        };
        line!(
            text,
            "| {} | **{}**<br>{} | {cost} | {:?} | {} |",
            picture("cards", id, 80),
            def.name,
            rarity(def.rarity),
            def.kind,
            card_text(id),
        );
    }
}

fn cards(text: &mut String) {
    line!(text, "\n## Cards");
    for cook in CookId::ALL {
        let title = format!("{}'s cards", cook.def().name);
        table_of_cards(text, &title, cook.def().style, |id| id.def().cook == Some(cook));
    }
    let free =
        |id: CardId, kinds: &[Kind]| id.def().cook.is_none() && kinds.contains(&id.def().kind);
    let pantry = [Kind::Attack, Kind::Trick, Kind::Dish, Kind::Habit];
    table_of_cards(text, "The pantry", "Every cook can find these.", |id| free(id, &pantry));
    let forest = "Small free cards from the forest. Moss brings most of them.";
    table_of_cards(text, "Finds", forest, |id| free(id, &[Kind::Find]));
    line!(text, "\nEvery night, each of these belongs to another mushroom:\n");
    for meaning in Meaning::ALL {
        let says = |known| plain(&text::effects(meaning.does(known)));
        let (new, known) = (says(false), says(true));
        if new == known {
            line!(text, "- {new}");
        } else {
            line!(text, "- {new} Once you know it, you give it to a guest instead: {known}");
        }
    }
    table_of_cards(
        text,
        "Messes",
        "Guests put them into your cards. The fire takes them, and after the fight they are gone.",
        |id| free(id, &[Kind::Mess]),
    );
}

fn spices(text: &mut String) {
    line!(
        text,
        "\n## Spices\n\nA card has room for one, and it stays there for the rest of the run.\n"
    );
    head(text, 40, &["Spice", "What it does on a card"]);
    for spice in Spice::ALL {
        line!(
            text,
            "| {} | **{}** | {} |",
            picture("spices", spice, 40),
            spice.name(),
            spice.text()
        );
    }
}

fn tools(text: &mut String) {
    line!(text, "\n## Tools\n\nThey work by themselves for the rest of the run.");
    for (tier, title) in [
        (Tier::Own, "From home"),
        (Tier::Common, "Common"),
        (Tier::Uncommon, "Uncommon"),
        (Tier::Rare, "Rare"),
        (Tier::Signature, "Left behind by bosses"),
    ] {
        line!(text, "\n### {title}\n");
        head(text, 40, &["Tool", "What it does"]);
        for tool in ToolId::of_tier(tier) {
            let def = tool.def();
            line!(text, "| {} | **{}** | {} |", picture("tools", tool, 40), def.name, def.text);
        }
    }
}

fn sauces(text: &mut String) {
    line!(text, "\n## Sauces\n\nThey work once and cost no Heat. Three fit into the apron.\n");
    head(text, 40, &["Sauce", "Rarity", "What it does"]);
    for sauce in SauceId::ALL {
        let def = sauce.def();
        line!(
            text,
            "| {} | **{}** | {} | {} |",
            picture("sauces", sauce, 40),
            def.name,
            rarity(def.rarity),
            plain(&text::sauce(*sauce)),
        );
    }
}

/// "9", or "4 × 2".
fn hits(damage: i32, times: i32) -> String {
    if times == 1 { damage.to_string() } else { format!("{damage} × {times}") }
}

fn move_text(plan: &Move) -> String {
    let mut parts: Vec<String> = Vec::new();
    for deed in plan.does {
        match deed {
            Deed::Hit(damage, times) => parts.push(format!("Hits for {}.", hits(*damage, *times))),
            Deed::HitPer(damage, _) => parts.push(format!("Hits for {damage}.")),
            _ => {}
        }
    }
    let rest = plain(&text::deeds(plan.does));
    if !rest.is_empty() {
        parts.push(rest);
    }
    format!("**{}:** {}", plan.name, parts.join(" "))
}

/// Where somebody sits. A guest that only another guest brings along is in the Dining Hall.
fn home(guest: GuestId) -> Floor {
    let sits = |floor: &Floor| {
        let mut groups = floor.light().iter().chain(floor.heavy()).chain(floor.big());
        groups.any(|group| group.contains(&guest)) || floor.bosses().contains(&guest)
    };
    Floor::ALL.into_iter().find(sits).unwrap_or(Floor::Hall)
}

fn guests(text: &mut String) {
    line!(
        text,
        "\n## Guests\n\nA guest leaves when its health or its hunger is gone. The numbers are for a night without\n\
         stars, and the damage is what arrives without Block."
    );
    for floor in Floor::ALL {
        line!(text, "\n### {}\n", floor.name());
        head(text, 96, &["Guest", "Health", "Hunger", "What it does"]);
        let mut own: Vec<GuestId> = GuestId::all().filter(|guest| home(*guest) == floor).collect();
        own.sort_by_key(|guest| guest.def().rank);
        for guest in own {
            let def = guest.def();
            let rank = match def.rank {
                Rank::Normal => "",
                Rank::Big => "<br>Big appetite",
                Rank::Boss => "<br>Boss",
            };
            let health = match def.health {
                (least, most) if least == most => most.to_string(),
                (least, most) => format!("{least} to {most}"),
            };
            let hunger =
                if def.hunger > 0 { def.hunger.to_string() } else { "Does not eat".to_owned() };
            let mut does: Vec<String> = Vec::new();
            if def.block > 0 {
                does.push(format!("Sits down with {} Block.", def.block));
            }
            does.extend(def.traits.iter().map(|(status, amount)| status.text(*amount)));
            does.extend(def.moves.iter().map(move_text));
            line!(
                text,
                "| {} | **{}**{rank} | {health} | {hunger} | {} |",
                picture("guests", guest, 96),
                def.name,
                does.join("<br>"),
            );
        }
    }
}

fn all_stars(text: &mut String) {
    line!(
        text,
        "\n## Stars\n\nWhoever wins with a cook can go in with one star more. Every star adds a rule, and the\n\
         rules of the stars before it stay.\n"
    );
    line!(text, "| Star | What it adds |\n| ---: | --- |");
    for star in 1..=MOST_STARS {
        line!(text, "| {star} | {} |", stars::text(star));
    }
}
