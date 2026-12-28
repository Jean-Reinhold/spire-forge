//! One run as a text, to see how the bot plays and how the rules feel.

use std::fmt::Write;

use carnage_core::content::cooks::CookId;
use carnage_core::fight::{Act, Card, Fight};
use carnage_core::run::{Choice, Run, Stage};

use crate::Bot;

pub fn trace(cook: CookId, stars: u8, seed: u64) -> String {
    let mut run = Run::new(cook, stars, seed);
    let mut bot = Bot::default();
    let mut out = String::new();
    let mut turn = 0;
    while !run.is_over() && run.fight().is_none_or(|fight| fight.turn < crate::LONGEST) {
        if let Some(fight) = run.fight()
            && fight.turn != turn
        {
            turn = fight.turn;
            table(&mut out, fight);
        }
        let choice = bot.decide(&run);
        if let (Choice::Act(act), Some(fight)) = (&choice, run.fight()) {
            let _ = writeln!(out, "    {}", act_text(fight, act));
        } else {
            let _ = writeln!(
                out,
                "{:?} {} | {}/{} health, {} coins | {} | {choice:?}",
                run.floor,
                run.hour,
                run.health,
                run.max,
                run.coins,
                stage(&run)
            );
            turn = 0;
        }
        if run.choose(choice).is_err() {
            break;
        }
    }
    let _ = writeln!(out, "{:?}", run.stage);
    out
}

fn stage(run: &Run) -> String {
    match &run.stage {
        Stage::Doors(doors) => {
            let names: Vec<String> = doors.iter().map(|door| format!("{door:?}")).collect();
            names.join(" / ")
        }
        Stage::Loot(loot) => {
            let cards: Vec<&str> = loot.cards.iter().map(|card| card.def().name).collect();
            format!("loot {}", cards.join(", "))
        }
        Stage::Fight(_) => "the fight is over".to_owned(),
        Stage::Lunch(gifts) => format!("lunch {gifts:?}"),
        Stage::Stove(_) => "small stove".to_owned(),
        Stage::Shop(_) => "shop".to_owned(),
        Stage::Pantry(things) => format!("pantry {things:?}"),
        Stage::Story(tale) => tale.id.def().title.to_owned(),
        Stage::Over(_) => "over".to_owned(),
    }
}

fn card_name(card: &Card) -> String {
    let spice = card.spice.map_or(String::new(), |spice| format!(" ({})", spice.name()));
    format!("{}{spice}", card.def().name)
}

fn table(out: &mut String, fight: &Fight) {
    let stuck = |body: &carnage_core::fight::Body| {
        let all: Vec<String> =
            body.stuck.iter().map(|(status, n)| format!("{} {n}", status.name())).collect();
        all.join(", ")
    };
    let _ = writeln!(
        out,
        "  turn {}: {} health, {} block, {} heat [{}] cake {:?} plates {}",
        fight.turn,
        fight.body.health,
        fight.body.block,
        fight.heat,
        stuck(&fight.body),
        fight.cake,
        fight.plates
    );
    for (guest, signs) in fight.guests.iter().zip(fight.signs()) {
        if guest.gone.is_some() {
            continue;
        }
        let sign = |sign: &Option<carnage_core::fight::Sign>| {
            sign.as_ref().map_or("?".to_owned(), |sign| format!("{} {:?}", sign.name, sign.hits))
        };
        let _ = writeln!(
            out,
            "    > {} {}/{} health, {}/{} hunger, {} block [{}] {} then {}",
            guest.id.def().name,
            guest.body.health,
            guest.body.max,
            guest.hunger,
            guest.appetite,
            guest.body.block,
            stuck(&guest.body),
            sign(&signs.now),
            sign(&signs.then)
        );
    }
    let hand: Vec<String> = fight.hand.iter().map(card_name).collect();
    let stove: Vec<String> = fight
        .stove
        .iter()
        .filter_map(|burner| burner.dish.as_ref())
        .map(|dish| {
            format!("{} {:?} x{}", card_name(&dish.card), fight.state_of(dish), dish.portions)
        })
        .collect();
    let _ = writeln!(out, "    hand: {} | stove: {}", hand.join(", "), stove.join(", "));
}

fn act_text(fight: &Fight, act: &Act) -> String {
    let at = |guest: &Option<usize>| {
        guest.map_or(String::new(), |guest| format!(" -> {}", fight.guests[guest].id.def().name))
    };
    match act {
        Act::Play(place, guest) => format!("{}{}", card_name(&fight.hand[*place]), at(guest)),
        Act::Stoke(place) => format!("stokes with {}", card_name(&fight.hand[*place])),
        Act::Serve(burner, guest) => {
            let dish = fight.stove[*burner].dish.as_ref();
            let name = dish.map_or("?", |dish| dish.card.def().name);
            format!("serves {name}{}", at(guest))
        }
        act => format!("{act:?}"),
    }
}
