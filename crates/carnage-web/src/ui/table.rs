//! The table: guests with their signs, the cook, the stove and the hand.

use std::fmt::Write;

use carnage_core::content::cards::{Kind, Layer, NEVER, Pile, State};
use carnage_core::content::cooks::CookId;
use carnage_core::content::guests::{Deed, Rank};
use carnage_core::content::sauces::SauceId;
use carnage_core::fight::{Ask, Body, Card, Dish, Exit, Fight, Guest, Sign, Signs};
use carnage_core::run::Run;
use carnage_core::text;
use maud::{Html, html};

use super::parts::{
    aloud, bar, button, card_aloud, card_button, card_class, card_face, card_tip, cook_picture,
    guest_picture, order, picture, rich, sign, slug, status_sign, tip,
};
use super::run_bar;
use crate::flow::{Command, Grip, Page};

/// How the table is shown now.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub grip: Option<Grip>,
    pub marks: &'a [usize],
    /// Something is still happening, and the player has to wait.
    pub busy: bool,
}

pub fn table(run: &Run, fight: &Fight, look: Look) -> Html {
    let signs = fight.signs();
    let aims = look.grip.is_some_and(|grip| aims(fight, grip));
    let many = fight.present().count() > 1;
    html! {
        main.table data-key="table" data-cook=(slug(fight.cook)) data-floor=(slug(run.floor))
            data-busy[look.busy] data-aims[aims && many] data-asks[fight.ask.is_some()]
        {
            (run_bar(run, Some(fight), look.grip))
            section.guests data-zone data-count=(fight.present().count()) aria-label="Guests" {
                @for (place, guest) in fight.guests.iter().enumerate() {
                    (guest_seat(place, guest, &signs[place], aims))
                }
            }
            (cook(fight, look.busy))
            (stove(fight, look))
            section.played data-key="played" aria-hidden="true" {
                @if let Some(card) = &fight.table {
                    div class=(card_class(card)) data-card=(card.uid) data-key={ "c" (card.uid) } {
                        (card_face(card, Some(fight)))
                    }
                }
            }
            (hand(fight, look))
            (low(fight, look.busy))
            @if let Some(ask) = &fight.ask {
                (question(fight, ask, look.marks))
            } @else if let Some(grip) = look.grip {
                (held(fight, grip, aims && many))
            }
        }
    }
}

/// Whether the held thing can be used now and needs a guest for it.
fn aims(fight: &Fight, grip: Grip) -> bool {
    match grip {
        Grip::Card(uid) => card_in_hand(fight, uid)
            .is_some_and(|card| fight.can_play(card).is_ok() && fight.aims(card)),
        Grip::Dish(burner) => fight.stove[burner].dish.is_some_and(|dish| {
            fight.serves(&dish).iter().any(carnage_core::content::cards::Do::aims)
        }),
        Grip::Sauce(place) => fight.sauces[place].is_some_and(SauceId::aims),
    }
}

fn card_in_hand(fight: &Fight, uid: u32) -> Option<&Card> {
    fight.hand.iter().find(|card| card.uid == uid)
}

// Guests

fn guest_seat(place: usize, guest: &Guest, signs: &Signs, aims: bool) -> Html {
    let def = guest.id.def();
    let gone = match guest.gone {
        None => "",
        Some(Exit::Beaten) => " gone beaten",
        Some(Exit::Full) => " gone full",
        Some(Exit::Broken) => " gone broken",
    };
    let rank = match def.rank {
        Rank::Normal => "",
        Rank::Big => " big",
        Rank::Boss => " boss",
    };
    let humble = guest.gone.is_none() && guest.is_humble();
    html! {
        button type="button" class={ "guest" (rank) (gone) } data-key={ "g" (place) }
            data-who=(place) data-do=(order(&Command::Guest(place))) data-tip
            disabled[guest.gone.is_some()] aria-disabled=(if aims { "false" } else { "true" })
            aria-label=(guest_aloud(guest, signs))
        {
            span.signs {
                @if let Some(own) = &signs.then { (board(own, if signs.both { "now" } else { "then" })) }
                @if let Some(own) = &signs.now { (board(own, "now")) }
                @if signs.now.is_none() && guest.gone.is_none() {
                    span.sign.now.stuck { (sign("stuck")) b { "Stuck" } }
                }
            }
            span.figure { (guest_picture(guest.id)) }
            span.plate {
                span.name { (def.name) @if humble { small { "humble" } } }
                span.bars {
                    (bar("health", guest.body.health, guest.body.max, None))
                    @if guest.appetite > 0 {
                        (bar("hunger", guest.hunger, guest.appetite, None))
                    }
                    (block(&guest.body))
                }
                (marks(&guest.body))
            }
            template {
                strong { (def.name) }
                p.line { (def.line) }
                @for (title, own) in [("Now", &signs.now), ("After that", &signs.then)] {
                    @if let Some(own) = own { p.plan { b { (title) ": " (own.name) } " " (rich(&plan_text(own))) } }
                }
                @if signs.then.is_none() && signs.now.is_some() {
                    p.plan { b { "After that:" } " Nobody can see it through the steam." }
                }
                @for (status, amount) in &guest.body.stuck {
                    p.meaning { b { (status.name()) } " " (status.text(*amount)) }
                }
            }
        }
    }
}

fn guest_aloud(guest: &Guest, signs: &Signs) -> String {
    let body = &guest.body;
    let mut out = format!("{}, {} of {} health", guest.id.def().name, body.health, body.max);
    if guest.appetite > 0 {
        let _ = write!(out, ", hunger {} of {}", guest.hunger, guest.appetite);
    }
    if body.block > 0 {
        let _ = write!(out, ", {} Block", body.block);
    }
    for (title, sign) in [("Now", &signs.now), ("Then", &signs.then)] {
        if let Some(sign) = sign {
            let _ = write!(out, ". {title}: {}. {}", sign.name, text::plain(&plan_text(sign)));
        }
    }
    out
}

/// What a move does in a sentence.
fn plan_text(sign: &Sign) -> String {
    let deeds = text::deeds(sign.does);
    if sign.hits.is_empty() {
        return deeds;
    }
    let mut out = format!("Hits you for {}.", hits(&sign.hits));
    if !deeds.is_empty() {
        out += " ";
        out += &deeds;
    }
    out
}

/// "9", "4 × 3" for hits that are all the same, or "12 + 7".
fn hits(hits: &[i32]) -> String {
    match hits {
        [first, rest @ ..] if !rest.is_empty() && rest.iter().all(|hit| hit == first) => {
            format!("{first} \u{d7} {}", hits.len())
        }
        hits => hits.iter().map(i32::to_string).collect::<Vec<_>>().join(" + "),
    }
}

/// One of the two signs over the head of a guest.
fn board(own: &Sign, class: &str) -> Html {
    let others = own.does.iter().filter(|deed| !deed.is_hit());
    html! {
        span class={ "sign " (class) } data-key={ (class) (own.name) } {
            @if !own.hits.is_empty() {
                (sign("hit")) b { (hits(&own.hits)) }
            }
            @for deed in others { (deed_sign(deed)) }
        }
    }
}

/// A small picture and a number for everything that is not a hit.
fn deed_sign(deed: &Deed) -> Html {
    let number = |amount: i32| html! { @if amount > 1 { small { (amount) } } };
    match *deed {
        Deed::Hit(..) | Deed::HitPer(..) => html! {},
        Deed::Block(amount) | Deed::BlockAll(amount) => html! { (sign("block")) (number(amount)) },
        Deed::HealAll(amount) => html! { (sign("health")) (number(amount)) },
        Deed::Gain(status, amount) | Deed::GainAll(status, amount) => {
            html! { span.up { (status_sign(status)) } (number(amount)) }
        }
        Deed::Lose(status) => html! { span.off { (status_sign(status)) } },
        Deed::Give(status, amount) => html! { (status_sign(status)) (number(amount)) },
        Deed::Mess(card, count, _) => {
            html! { span.mess { (picture("cards", &slug(card))) } (number(count)) }
        }
        Deed::Steal => html! { (sign("hunger")) },
        Deed::ClearRaw => html! { (picture("rooms", "stove")) },
        Deed::Chill(..) => html! { (sign("chilled")) },
        Deed::Pull(count) => html! { (sign("gone")) (number(count)) },
        Deed::Bring(_) => html! { (picture("rooms", "guests")) },
    }
}

fn block(body: &Body) -> Html {
    html! {
        @if body.block > 0 {
            span.block data-key={ "block" (body.block) } { (sign("block")) b { (body.block) } (aloud(" Block")) }
        }
    }
}

/// Everything that sticks to somebody.
fn marks(body: &Body) -> Html {
    html! {
        span.marks {
            @for (status, amount) in &body.stuck {
                span.mark.bad[status.def().bad] data-key={ (slug(status)) } data-tip {
                    (status_sign(*status))
                    @if *amount > 1 { b { (amount) } }
                    (aloud(status.name()))
                    (tip(status.name(), &text::marked(&status.text(*amount))))
                }
            }
        }
    }
}

// The cook

fn cook(fight: &Fight, busy: bool) -> Html {
    let body = &fight.body;
    let outlook = if busy { 0 } else { fight.outlook() };
    html! {
        section.cook data-who="cook" data-key="cook" aria-label=(fight.cook.def().name) {
            span.figure { (cook_picture(fight.cook)) }
            (special(fight))
            span.plate {
                span.name { (fight.cook.def().name) }
                span.bars {
                    (bar("health", body.health, body.max, Some(body.health + outlook.min(0))))
                    (block(body))
                }
                (marks(body))
            }
        }
    }
}

/// What only this cook has.
fn special(fight: &Fight) -> Html {
    match fight.cook {
        CookId::Berta => html! {},
        CookId::Moss => html! {
            ul.mushrooms aria-label="Mushrooms" {
                @for (which, id) in carnage_core::content::cards::CardId::MUSHROOMS.iter().enumerate() {
                    @let known = fight.mushrooms.known[which];
                    @let card = Card::new(0, *id, None);
                    li.known[known] data-key=(slug(id)) data-tip {
                        (picture("cards", &slug(id)))
                        @if !known { b { "?" } }
                        (tip(id.def().name, &text::card(&card, Some(fight))))
                    }
                }
            }
        },
        CookId::Luc => html! {
            div.cake data-tip aria-label=(super::parts::count(fight.cake.len(), "layer")) {
                @for (place, layer) in fight.cake.iter().enumerate() {
                    span class={ "layer " (slug(layer)) } data-key={ "l" (place) (slug(layer)) } style={ "--i:" (place) } {
                        (picture("layers", &slug(layer)))
                        b { (fight.layer_value(place)) }
                    }
                }
                (picture("layers", "plate"))
                template {
                    strong { "Cake" }
                    @if fight.cake.is_empty() { p { "There is no cake yet." } }
                    @for (place, layer) in fight.cake.iter().enumerate().rev() {
                        p { (rich(&layer_text(*layer, fight.layer_value(place)))) }
                    }
                }
            }
        },
        CookId::Olli => {
            let limit = fight.pile_limit();
            html! {
                div.pile.high[fight.plates * 10 >= limit * 7] data-tip
                    aria-label={ (fight.plates) " of " (limit) " plates" }
                {
                    @for place in 0..fight.plates {
                        span.dish data-key={ "p" (place) } style={ "--i:" (place) } { (picture("layers", "plate")) }
                    }
                    b { (fight.plates) small { "/" (limit) } }
                    (tip("Plates", &format!("At {limit} [plates] the pile falls on everybody.")))
                }
            }
        }
    }
}

fn layer_text(layer: Layer, value: i32) -> String {
    match layer {
        Layer::Sponge => format!("Sponge: [feeds] a guest {value}.").replace("[feeds]", "feeds"),
        Layer::Cream => format!("Cream: {value} [Block]."),
        Layer::Jam => format!("Jam: {value} damage."),
        Layer::Caramel => format!("Caramel: {value} [Burning]."),
        Layer::Candle => format!("Candle: {value} damage to all guests."),
    }
}

// The stove

fn stove(fight: &Fight, look: Look) -> Html {
    let card = match look.grip {
        Some(Grip::Card(uid)) => card_in_hand(fight, uid),
        _ => None,
    };
    let stokes = fight.can_stoke();
    let burn = card.is_some() && stokes.is_ok() && !look.busy;
    let left = fight.stokes_per_turn() - fight.tally.stokes;
    let puts = card.is_some_and(|card| card.def().kind == Kind::Dish);
    html! {
        section.stove data-zone data-key="stove" data-count=(fight.stove.len()) aria-label="Stove" {
            div.burners {
                @for (place, burner) in fight.stove.iter().enumerate() {
                    @if let Some(dish) = &burner.dish {
                        (pan(fight, place, dish, burner.cold, look))
                    } @else {
                        span.burner.empty.cold[burner.cold > 0].wanted[puts] data-key={ "b" (place) } data-burner=(place) {
                            @if burner.cold > 0 { span.frost { (sign("chilled")) b { (burner.cold) } } }
                        }
                    }
                }
            }
            @if fight.stokes_per_turn() > 0 {
                button.fire type="button" data-do=(order(&Command::Burn)) data-tip
                    data-fire data-lit[left > 0] aria-disabled=(if burn { "false" } else { "true" })
                {
                    (sign("stoke"))
                    span { "Fire" small { @if left > 0 { "+1 Heat" } @else { "has enough" } } }
                    kbd.x aria-hidden="true" {}
                    (tip("The fire", &format!(
                        "Put a card into the fire and get 1 [Heat]. You can do that {} in every turn. \
                         A [mess] is gone for good.",
                        if fight.stokes_per_turn() == 1 { "once" } else { "twice" }
                    )))
                }
            }
        }
    }
}

/// A dish on a burner: how far it is, and how often it can be served.
fn pan(fight: &Fight, place: usize, dish: &Dish, cold: u8, look: Look) -> Html {
    let state = fight.state_of(dish);
    let (ready, burns) = fight.turns_of(&dish.card);
    let name = dish.card.def().name;
    let (class, word, next) = match state {
        State::Raw => ("raw", "Raw", format!("done in {}", ready - dish.age)),
        State::Done if burns == NEVER => ("done", "Done", "stays good".to_owned()),
        State::Done => ("done", "Done", format!("burns in {}", burns - dish.age)),
        State::Burnt => ("burnt", "Burnt", String::new()),
    };
    let taken = look.grip == Some(Grip::Dish(place));
    let track = if burns == NEVER { ready + 1 } else { burns + 1 };
    html! {
        button type="button" class={ "burner " (class) } data-key={ "b" (place) } data-burner=(place)
            data-do=(order(&Command::Take(Grip::Dish(place)))) data-tip aria-pressed=(taken.to_string())
            aria-disabled=[is_asked(fight)]
            aria-label={ (name) ", " (word) (if next.is_empty() { "" } else { ", " }) (next) }
        {
            span.pan {
                (picture("cards", &slug(dish.card.id)))
                @if state == State::Burnt { span.smoke { i {} i {} i {} } }
                @if state == State::Done { span.steam { i {} i {} } }
            }
            span.track {
                @for turn in 0..track.min(9) {
                    i.here[turn == dish.age.min(track - 1)].ready[turn >= ready].burnt[burns != NEVER && turn >= burns] {}
                }
            }
            span.state { b { (word) } @if !next.is_empty() { small { (next) } } }
            @if dish.portions > 1 { span.portions { "\u{d7}" (dish.portions) } }
            @if cold > 0 { span.frost { (sign("chilled")) b { (cold) } } }
            @if let Some(spice) = dish.card.spice { span.spice { (picture("spices", &slug(spice))) } }
            template {
                strong { (name) }
                @for (word, own) in [("Raw", State::Raw), ("Done", State::Done), ("Burnt", State::Burnt)] {
                    @if !(own == State::Burnt && burns == NEVER) {
                        p.plan.now[own == state] {
                            b { (word) ":" } " " (rich(&text::dish(&dish.card, own, Some(fight))))
                        }
                    }
                }
            }
        }
    }
}

// The hand

/// While there is a question on the table, nothing behind it reacts.
pub fn is_asked(fight: &Fight) -> Option<&'static str> {
    fight.ask.is_some().then_some("true")
}

/// How far a card is from the middle of the hand, counted in cards.
fn from_middle(place: usize, count: usize) -> f32 {
    place as f32 - (count as f32 - 1.0) / 2.0
}

fn hand(fight: &Fight, look: Look) -> Html {
    let count = fight.hand.len();
    let off = is_asked(fight);
    html! {
        section.hand data-zone data-key="hand" style={ "--n:" (count.max(1)) } aria-label="Your hand" {
            @for (place, card) in fight.hand.iter().enumerate() {
                @let from = from_middle(place, count);
                @let taken = look.grip == Some(Grip::Card(card.uid));
                @let ready = fight.can_play(card).is_ok();
                button type="button" class={ (card_class(card)) } data-key={ "c" (card.uid) } data-card=(card.uid)
                    data-aims[fight.aims(card)] data-off[!ready] aria-pressed=(taken.to_string())
                    style=(format!("--i:{place};--d:{from:.1};--dd:{:.2}", from * from))
                    data-do=(order(&Command::Take(Grip::Card(card.uid)))) data-tip aria-disabled=[off]
                    aria-label=(card_aloud(card, Some(fight)))
                {
                    (card_face(card, Some(fight)))
                    (card_tip(card, Some(fight)))
                }
            }
        }
    }
}

/// Heat, the piles and the button that ends the turn.
fn low(fight: &Fight, busy: bool) -> Html {
    let outlook = if busy { 0 } else { fight.outlook() };
    let can_play = fight.hand.iter().any(|card| fight.can_play(card).is_ok());
    let pile = |pile: Pile, name: &str, cards: usize| {
        html! {
            button type="button" class={ "stack " (slug(pile)) } data-stack=(slug(pile))
                data-do=(order(&Command::Open(Page::Pile(pile))))
                aria-label={ (name) ", " (super::parts::count(cards, "card")) }
            {
                (sign(&slug(pile))) b data-key={ (slug(pile)) (cards) } { (cards) }
            }
        }
    };
    html! {
        section.low data-zone data-key="low" {
            div.heat data-tip aria-label={ (fight.heat) " Heat" } {
                (sign("heat"))
                b data-key={ "heat" (fight.heat) } { (fight.heat) }
                (tip("Heat", "Cards cost [Heat]. What is left at the end of your turn is gone."))
            }
            (pile(Pile::Draw, "Draw pile", fight.draw.len()))
            (pile(Pile::Discard, "Discard pile", fight.discard.len()))
            @if !fight.gone.is_empty() { (pile(Pile::Gone, "Used up", fight.gone.len())) }
            button.end type="button" data-key="end" data-do=(order(&Command::EndTurn))
                data-ready[!can_play] aria-disabled=(if busy || fight.ask.is_some() { "true" } else { "false" })
            {
                span { "End turn" }
                small.bad[outlook < 0] {
                    @if busy { "\u{2026}" }
                    @else if outlook < 0 { (outlook) " health" }
                    @else if outlook > 0 { "+" (outlook) " health" }
                    @else { "nothing hurts" }
                }
                kbd.y aria-hidden="true" {}
            }
        }
    }
}

// What the player holds

fn held(fight: &Fight, grip: Grip, choose: bool) -> Html {
    // The buttons stand over the thing that they are for.
    let (what, place) = match grip {
        Grip::Card(uid) => {
            let count = fight.hand.len();
            let place = fight.hand.iter().position(|card| card.uid == uid).unwrap_or(0);
            ("card", format!("--n:{count};--d:{:.1}", from_middle(place, count)))
        }
        Grip::Dish(_) => ("dish", format!("--rows:{}", fight.stove.len().div_ceil(2))),
        Grip::Sauce(_) => ("sauce", String::new()),
    };
    // On a phone, the thing opens in large, and the second tap lands on it.
    let second_tap = |works: bool| (works && !choose).then(|| order(&Command::Use));
    html! {
        aside.held data-key="held" data-for=(what) style=(place) {
            @match grip {
                Grip::Card(uid) => {
                    @if let Some(card) = card_in_hand(fight, uid) {
                        div class={ (card_class(card)) " large" } data-do=[second_tap(fight.can_play(card).is_ok())] {
                            (card_face(card, Some(fight)))
                        }
                        div.acts {
                            (use_button(fight.can_play(card).err().map(carnage_core::fight::Refusal::text), choose, "Play"))
                            @if let Err(refusal) = fight.can_stoke() {
                                @if fight.stokes_per_turn() > 0 { p.why { (refusal.text()) } }
                            } @else {
                                (button(&Command::Burn, "burn", "Into the fire: +1 Heat"))
                            }
                        }
                    }
                }
                Grip::Dish(burner) => {
                    @if let Some(dish) = &fight.stove[burner].dish {
                        div class={ (card_class(&dish.card)) " large " (slug(fight.state_of(dish))) } data-do=[second_tap(true)] {
                            (card_face(&dish.card, Some(fight)))
                        }
                        div.acts { (use_button(None, choose, &format!("Serve it {}", state_word(fight.state_of(dish))))) }
                    }
                }
                Grip::Sauce(place) => {
                    @if let Some(sauce) = fight.sauces[place] {
                        div.bottle {
                            (picture("sauces", &slug(sauce)))
                            strong { (sauce.def().name) }
                            p { (rich(&text::sauce(sauce))) }
                            p.line { (sauce.def().line) }
                        }
                        div.acts {
                            (use_button(None, choose, "Open it"))
                            (button(&Command::PourAway, "", "Pour it away"))
                        }
                    }
                }
            }
            button.drop type="button" data-do=(order(&Command::Drop)) aria-label="Put it back" { "\u{d7}" }
        }
    }
}

fn state_word(state: State) -> &'static str {
    match state {
        State::Raw => "raw",
        State::Done => "done",
        State::Burnt => "burnt",
    }
}

/// The button that uses what the player holds, or the reason why there is none.
fn use_button(refusal: Option<&str>, choose: bool, label: &str) -> Html {
    html! {
        @if let Some(why) = refusal {
            p.why { (why) }
        } @else if choose {
            p.choose { "Choose a guest." }
        } @else {
            (button(&Command::Use, "main", label))
        }
    }
}

// Questions

fn question(fight: &Fight, ask: &Ask, marks: &[usize]) -> Html {
    let enough = (ask.least..=ask.most).contains(&marks.len());
    let single = (ask.least, ask.most) == (1, 1);
    html! {
        section.question.glass data-key="question" role="dialog" aria-label=(ask.text()) {
            h2 { (ask.text()) }
            ul.cards.choices {
                @for (place, card) in ask.choices.iter().enumerate() {
                    li.marked[marks.contains(&place)] data-key={ "q" (card.uid) } {
                        (card_button(card, Some(fight), &Command::Mark(place), false))
                    }
                }
            }
            @if !single {
                button.button.main type="button" data-do=(order(&Command::Answer)) aria-disabled=(if enough { "false" } else { "true" }) {
                    @if marks.is_empty() && ask.least == 0 { "None of them" } @else { "Done" }
                }
            }
        }
    }
}
