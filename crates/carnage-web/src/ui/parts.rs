//! Small pieces of pages: texts, pictures, cards, bars and buttons.

use std::fmt::{Debug, Write};

use carnage_core::content::cards::{Cost, Kind, NEVER, Rarity, State};
use carnage_core::content::cooks::CookId;
use carnage_core::content::guests::GuestId;
use carnage_core::content::sauces::SauceId;
use carnage_core::content::spices::Spice;
use carnage_core::content::status::Status;
use carnage_core::content::tools::{Tier, ToolId};
use carnage_core::content::words;
use carnage_core::fight::{Card, DeckCard, Fight};
use carnage_core::text;
use maud::{Html, html};

use crate::flow::Command;

/// A command as a button carries it.
pub fn order(command: &Command) -> String {
    serde_json::to_string(command).unwrap_or_default()
}

/// The name of a thing in files and classes: `OldPotato` is `old-potato`.
pub fn slug(id: impl Debug) -> String {
    let name = format!("{id:?}");
    let mut out = String::with_capacity(name.len() + 4);
    for (place, sign) in name.chars().enumerate() {
        if sign.is_uppercase() && place > 0 {
            out.push('-');
        }
        out.extend(sign.to_lowercase());
    }
    out
}

pub fn picture(folder: &str, name: &str) -> Html {
    html! { img src={ "art/" (folder) "/" (name) ".svg" } alt="" draggable="false"; }
}

/// A sign of the rules, such as a flame for Heat.
pub fn sign(name: &str) -> Html {
    picture("signs", name)
}

/// The habits of the cooks share one sign.
pub fn status_sign(status: Status) -> Html {
    let habit = status > Status::Foam && status < Status::Wobbles;
    sign(&if habit { "habit".to_owned() } else { slug(status) })
}

pub fn cook_picture(cook: CookId) -> Html {
    picture("cooks", &slug(cook))
}

pub fn guest_picture(guest: GuestId) -> Html {
    picture("guests", &slug(guest))
}

// Texts

/// Turns the markup of the core into HTML: words in gold, and numbers that changed.
pub fn rich(text: &str) -> Html {
    let mut out = String::with_capacity(text.len() + 32);
    let mut signs = text.chars();
    while let Some(sign) = signs.next() {
        match sign {
            '[' => out.push_str("<b class=\"word\">"),
            ']' | '}' => out.push_str("</b>"),
            '{' => out.push_str(if signs.next() == Some('+') {
                "<b class=\"up\">"
            } else {
                "<b class=\"down\">"
            }),
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            sign => out.push(sign),
        }
    }
    Html::from_already_escaped(out)
}

/// The words of the rules in a text, each of them once, with what they mean.
pub fn glossary(text: &str) -> Vec<(&'static str, &'static str)> {
    let mut all: Vec<(&str, &str)> = Vec::new();
    for word in text.split('[').skip(1).filter_map(|rest| rest.split(']').next()) {
        if let Some(own) = words::meaning(word)
            && !all.contains(&own)
        {
            all.push(own);
        }
    }
    all
}

/// The content of a tooltip. The page shows it for whatever has the pointer or the focus.
pub fn tip(title: &str, text: &str) -> Html {
    html! {
        template {
            @if !title.is_empty() { strong { (title) } }
            @if !text.is_empty() { p { (rich(text)) } }
            (meanings(text))
        }
    }
}

fn meanings(text: &str) -> Html {
    html! {
        @for (word, meaning) in glossary(text) {
            p.meaning { b { (word) } " " (meaning) }
        }
    }
}

/// "1 card" or "3 cards".
pub fn count(count: usize, thing: &str) -> String {
    if count == 1 { format!("1 {thing}") } else { format!("{count} {thing}s") }
}

/// Text for a screen reader only.
pub fn aloud(text: &str) -> Html {
    html! { span.sr { (text) } }
}

// Buttons

/// `class` can be `main` for the one button that goes on.
pub fn button(command: &Command, class: &str, label: &str) -> Html {
    html! { button type="button" class={ "button " (class) } data-do=(order(command)) { (label) } }
}

/// The button that leaves a page. Escape and Circle do the same.
pub fn back() -> Html {
    html! {
        button.back type="button" data-do=(order(&Command::Back)) aria-label="Back" {
            span aria-hidden="true" { "\u{2190}" } " Back"
        }
    }
}

// Bars

/// A bar with its numbers. `after` is the share that is left after this turn.
pub fn bar(class: &str, now: i32, most: i32, after: Option<i32>) -> Html {
    let part = |value: i32| (value.max(0) as f32 / most.max(1) as f32).min(1.0);
    html! {
        span class={ "bar " (class) }
            style=(format!("--part:{:.3};--after:{:.3}", part(now), part(after.unwrap_or(now))))
        {
            i {} em {}
            span { (now) small { "/" (most) } }
        }
    }
}

// Cards

pub fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Attack => "Attack",
        Kind::Trick => "Trick",
        Kind::Dish => "Dish",
        Kind::Habit => "Habit",
        Kind::Find => "Find",
        Kind::Mess => "Mess",
    }
}

fn rarity_class(rarity: Rarity) -> &'static str {
    match rarity {
        Rarity::Basic | Rarity::Special => "basic",
        Rarity::Common => "common",
        Rarity::Uncommon => "uncommon",
        Rarity::Rare => "rare",
    }
}

/// The classes of a card: what it is and how rare it is.
pub fn card_class(card: &Card) -> String {
    let def = card.def();
    format!("card {} {}", slug(def.kind), rarity_class(def.rarity))
}

/// A card of the deck as it would be at the start of a fight.
pub fn as_card(card: DeckCard) -> Card {
    Card::new(0, card.id, card.spice)
}

/// Everything on the card in plain words.
pub fn card_aloud(card: &Card, fight: Option<&Fight>) -> String {
    let def = card.def();
    let cost = fight.map_or_else(|| card.printed_cost(), |fight| fight.cost_of(card));
    let mut out = def.name.to_owned();
    if let Some(cost) = cost {
        let _ = write!(out, ", {cost} Heat");
    }
    if let Some(spice) = card.spice {
        let _ = write!(out, ", with {}", spice.name());
    }
    out += ". ";
    out + &text::plain(&card_text(card, fight))
}

/// The whole text of a card, with all states of a dish.
fn card_text(card: &Card, fight: Option<&Fight>) -> String {
    let mut out = text::card(card, fight);
    if card.def().dish.is_some() {
        let states = [("Raw", State::Raw), ("Done", State::Done), ("Burnt", State::Burnt)];
        for (name, state) in states {
            let _ = write!(out, " {name}: {}", text::dish(card, state, fight));
        }
    }
    out
}

/// What is printed on a card. The caller draws the frame around it.
pub fn card_face(card: &Card, fight: Option<&Fight>) -> Html {
    let def = card.def();
    let cost = fight.map_or_else(|| card.printed_cost(), |fight| fight.cost_of(card));
    let usual = match def.cost {
        Cost::Heat(cost) => cost,
        Cost::None => 0,
    };
    html! {
        @if let Some(cost) = cost {
            span.cost.cheap[cost < usual].dear[cost > usual] { (cost) }
        }
        span.name { (def.name) }
        span.art { (picture("cards", &slug(card.id))) }
        span.kind {
            (kind_name(def.kind))
            @if let Some(dish) = def.dish.as_ref().filter(|dish| dish.portions > 1) {
                " \u{b7} " (dish.portions) " portions"
            }
        }
        @if def.dish.is_some() {
            (dish_rows(card, fight))
        } @else {
            span.text { (rich(&text::card(card, fight))) }
        }
        @if let Some(spice) = card.spice {
            span.spice { (picture("spices", &slug(spice))) }
        }
    }
}

/// The three states of a dish, one below the other.
fn dish_rows(card: &Card, fight: Option<&Fight>) -> Html {
    let turns = fight.map_or_else(|| card.turns(), |fight| Some(fight.turns_of(card)));
    let (ready, burns) = turns.unwrap_or((1, NEVER));
    let row = |class: &str, name: &str, turn: String, state: State| {
        html! {
            span class=(class) {
                b { (name) @if !turn.is_empty() { i { (turn) } } }
                span { (rich(&text::dish(card, state, fight))) }
            }
        }
    };
    html! {
        span.states {
            (row("raw", "Raw", String::new(), State::Raw))
            (row("done", "Done", format!(" in {ready}"), State::Done))
            @if burns == NEVER {
                span.burnt { b { "Never burns" } }
            } @else {
                (row("burnt", "Burnt", format!(" in {burns}"), State::Burnt))
            }
        }
        @let rest = text::card(card, fight);
        @if !rest.is_empty() { span.text { (rich(&rest)) } }
    }
}

/// The tooltip of a card: its words, and what its spice does.
pub fn card_tip(card: &Card, fight: Option<&Fight>) -> Html {
    let text = card_text(card, fight);
    let spice = card.spice.map(|spice| (spice.name(), text::marked(spice.text())));
    let all = spice.as_ref().map_or_else(|| text.clone(), |(_, more)| format!("{text} {more}"));
    html! {
        @if text.contains('[') || spice.is_some() {
            template {
                @if let Some((name, text)) = &spice {
                    p.meaning { b { (name) } " " (rich(text)) }
                }
                (meanings(&all))
            }
        }
    }
}

/// A card that a player can choose. When it is `off`, it can only be read.
pub fn card_button(card: &Card, fight: Option<&Fight>, command: &Command, off: bool) -> Html {
    html! {
        button type="button" class=(card_class(card)) data-do=(order(command)) data-tip
            aria-disabled=[off.then_some("true")] aria-label=(card_aloud(card, fight))
        {
            (card_face(card, fight))
            (card_tip(card, fight))
        }
    }
}

/// A card that is only there to be read.
pub fn card_still(card: &Card, more: &str) -> Html {
    html! {
        div class={ (card_class(card)) " " (more) } data-tip role="img"
            aria-label=(card_aloud(card, None))
        {
            (card_face(card, None))
            (card_tip(card, None))
        }
    }
}

// Things

pub fn tier_name(tier: Tier) -> &'static str {
    match tier {
        Tier::Own => "Own tool",
        Tier::Common => "Common tool",
        Tier::Uncommon => "Uncommon tool",
        Tier::Rare => "Rare tool",
        Tier::Signature => "Signature tool",
    }
}

pub fn tool_tip(tool: ToolId) -> Html {
    let def = tool.def();
    let text = text::marked(def.text);
    html! {
        template {
            strong { (def.name) }
            p { (rich(&text)) }
            p.line { (def.line) }
            (meanings(&text))
        }
    }
}

pub fn sauce_tip(sauce: SauceId) -> Html {
    tip(sauce.def().name, &text::sauce(sauce))
}

/// Something that a player can take or buy: a picture, a name and what it does.
pub struct Ware<'a> {
    pub folder: &'a str,
    pub picture: String,
    pub name: &'a str,
    pub kind: &'a str,
    pub text: String,
}

impl Ware<'_> {
    pub fn tool(tool: ToolId) -> Self {
        let def = tool.def();
        Self {
            folder: "tools",
            picture: slug(tool),
            name: def.name,
            kind: tier_name(def.tier),
            text: text::marked(def.text),
        }
    }

    pub fn sauce(sauce: SauceId) -> Self {
        Self {
            folder: "sauces",
            picture: slug(sauce),
            name: sauce.def().name,
            kind: "Sauce",
            text: text::sauce(sauce),
        }
    }

    pub fn spice(spice: Spice) -> Self {
        Self {
            folder: "spices",
            picture: slug(spice),
            name: spice.name(),
            kind: "Spice",
            text: text::marked(spice.text()),
        }
    }

    /// `below` stands under the text, for example a price.
    pub fn button(&self, command: &Command, off: bool, below: &Html) -> Html {
        html! {
            button.ware type="button" data-do=(order(command)) data-tip aria-disabled=[off.then_some("true")] {
                (picture(self.folder, &self.picture))
                span.body {
                    strong { (self.name) }
                    small { (self.kind) }
                    span.text { (rich(&self.text)) }
                }
                (below)
                @if !glossary(&self.text).is_empty() { template { (meanings(&self.text)) } }
            }
        }
    }
}

/// A row of stars, for how hard a run is.
pub fn stars(stars: u8) -> Html {
    html! {
        span.stars role="img" aria-label=(count(usize::from(stars), "star")) {
            @for _ in 0..stars { i { "\u{2605}" } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup_becomes_html_and_nothing_else_does() {
        let html = rich("Get {+9} [Block] & lose {-3} <b>.").into_string();
        assert_eq!(
            html,
            "Get <b class=\"up\">9</b> <b class=\"word\">Block</b> &amp; lose \
             <b class=\"down\">3</b> &lt;b&gt;."
        );
        assert_eq!(slug(GuestId::OldPotato), "old-potato");
    }

    #[test]
    fn a_glossary_names_every_word_once() {
        let all = glossary("[Feed] a guest. [feed] it again. Get 2 [plates].");
        let words: Vec<&str> = all.into_iter().map(|(word, _)| word).collect();
        assert_eq!(words, ["Feed", "Plates"]);
    }
}
