//! The title, and the pages that open on top of everything else.

use carnage_core::content::cards::{CardId, Kind, Pile};
use carnage_core::content::cooks::CookId;
use carnage_core::content::guests::{GuestId, Rank};
use carnage_core::content::stars as levels;
use carnage_core::content::tools::ToolId;
use carnage_core::content::words::WORDS;
use carnage_core::fight::{Card, Exit, Fight};
use carnage_core::progress::{Night, Progress};
use carnage_core::run::Run;
use maud::{Html, html};

use super::house::{cook_and_stars, rooms_left, whereabouts};
use super::parts::{
    aloud, as_card, back, button, card_still, cook_picture, count, guest_picture, order, picture,
    sign, slug, stars, tool_tip,
};
use crate::flow::{Command, Flow, Order, Page, Slider, Switch, Tab, dish_of};
use crate::save::Settings;

const SOURCE: &str = "https://github.com/Jean-Reinhold/spire-forge";

/// The front of the house.
pub fn title(flow: &Flow, day: u32) -> Html {
    let saved = flow.vault.run();
    let (order, _) = dish_of(day);
    let tried = flow.progress.day.as_ref().filter(|night| night.day == Some(day));
    html! {
        main.title data-key="title" {
            header {
                h1 { span { "À la" } " Carnage" }
                p { "Dinner is a hundred years late, and it got up." }
            }
            nav {
                @if let Some((run, _)) = &saved {
                    button.entry.first type="button" data-first data-do=(super::parts::order(&Command::Continue)) {
                        (cook_picture(run.cook))
                        span { strong { "Go on" } small { (cook_and_stars(run.cook, run.stars)) " \u{b7} " (whereabouts(run.floor, run.hour)) } }
                    }
                }
                button type="button" class={ "entry" (if saved.is_none() { " first" } else { "" }) } data-first[saved.is_none()]
                    data-do=(super::parts::order(&Command::Open(Page::Cooks)))
                {
                    (picture("rooms", "dinner"))
                    span { strong { "Go in" } small { "Choose who is hungry for trouble" } }
                }
                button.entry type="button" data-do=(super::parts::order(&Command::Open(Page::Dish))) {
                    (picture("rooms", "story"))
                    span {
                        strong { "Dish of the day" }
                        small {
                            @if let Some(night) = tried { "Today: " (reached(night)) }
                            @else { (cook_and_stars(order.cook, order.stars)) ", the same for everybody" }
                        }
                    }
                }
                div.small {
                    (button(&Command::Open(Page::Book(Tab::Nights)), "", "The book"))
                    (button(&Command::Open(Page::Help), "", "How to play"))
                    (button(&Command::Open(Page::Settings), "", "Settings"))
                }
            }
            footer {
                a href=(SOURCE) target="_blank" rel="noopener" { "Version " (env!("CARGO_PKG_VERSION")) }
                @if !flow.vault.works() {
                    span.danger { "This browser does not store anything. Your night ends when you close the page." }
                }
            }
        }
    }
}

fn reached(night: &Night) -> String {
    match night.won {
        Some(Exit::Full) => "the Hearth was fed".to_owned(),
        Some(_) => "the fire is out".to_owned(),
        None => whereabouts(night.floor, night.hour),
    }
}

/// The frame of a page on top.
fn sheet(class: &str, title: &str, content: &Html) -> Html {
    html! {
        section class={ "page glass " (class) } data-key=(class) role="dialog" aria-label=(title) {
            header.head { (back()) h1 { (title) } }
            div.content { (content) }
        }
    }
}

// Before a run

pub fn cooks(order: Order, progress: &Progress, saved: Option<&Run>) -> Html {
    let own = order.cook.def();
    let locked = progress.is_locked(order.cook);
    let most = progress.stars(order.cook);
    sheet(
        "cooks",
        "Who goes in?",
        &html! {
            ul.row.choices {
                @for cook in CookId::ALL {
                    @let def = cook.def();
                    @let closed = progress.is_locked(cook).is_some();
                    li {
                        button.person.locked[closed] type="button" data-do=(super::parts::order(&Command::Cook(cook)))
                            aria-pressed=((cook == order.cook).to_string()) data-first[cook == order.cook]
                        {
                            (cook_picture(cook))
                            strong { @if closed { "?" } @else { (def.name) } }
                            small { (def.trade) }
                        }
                    }
                }
            }
            div.about data-key={ "about-" (slug(order.cook)) } {
                @if let Some(how) = locked {
                    h2 { "Somebody else" }
                    p { "Has not come yet. " (how) }
                } @else {
                    h2 { (own.name) small { (own.trade) } }
                    p.line { (own.about) }
                    p { (own.style) }
                    ul.facts {
                        li { (sign("health")) b { (own.health) } " health" }
                        li data-tip tabindex="0" { (picture("tools", &slug(own.tool))) b { (own.tool.def().name) } (tool_tip(own.tool)) }
                    }
                }
            }
            @if locked.is_none() {
                div.level {
                    @if most > 0 {
                        fieldset.steps {
                            legend { "Stars" }
                            @for number in 0..=most {
                                button type="button" data-do=(super::parts::order(&Command::Stars(number))) aria-pressed=((number == order.stars).to_string()) {
                                    @if number == 0 { "None" } @else { (number) "\u{2605}" }
                                }
                            }
                        }
                        ul.rules {
                            @for number in 1..=order.stars { li { (levels::text(number)) } }
                            @if order.stars == 0 { li { (levels::text(0)) } }
                        }
                    }
                    (warning(saved))
                    (button(&Command::Start, "main", "Go in"))
                }
            }
        },
    )
}

/// A run that waits ends when another one begins. Nobody should find that out afterwards.
fn warning(saved: Option<&Run>) -> Html {
    html! {
        @if let Some(run) = saved {
            p.why { (run.cook.def().name) " is still in there: " (whereabouts(run.floor, run.hour)) ". Going in now ends that night." }
        }
    }
}

/// The dish of the day. `saved` is the run that waits, with its day.
pub fn dish(day: u32, progress: &Progress, saved: Option<&(Run, Option<u32>)>) -> Html {
    let (order, _) = dish_of(day);
    let def = order.cook.def();
    let tried = progress.day.as_ref().filter(|night| night.day == Some(day));
    let is_todays = |(_, own): &&(Run, Option<u32>)| *own == Some(day);
    let today = saved.filter(is_todays).map(|(run, _)| run);
    let other = saved.filter(|saved| !is_todays(saved)).map(|(run, _)| run);
    sheet(
        "dish",
        "Dish of the day",
        &html! {
            figure.host { (cook_picture(order.cook)) }
            div.about {
                h2 { (def.name) small { (def.trade) } @if order.stars > 0 { " " (stars(order.stars)) } }
                p { "Today, everybody gets the same cook, the same doors and the same luck. Only the first try counts." }
                ul.rules { @for number in 1..=order.stars { li { (levels::text(number)) } } }
            }
            div.level {
                @if let Some(run) = today {
                    p { "You are in the middle of it: " (whereabouts(run.floor, run.hour)) "." }
                    (button(&Command::Daily, "main", "Go on"))
                } @else {
                    @if let Some(night) = tried {
                        p { "Your first try today: " (reached(night)) ". From now on it is practice." }
                    }
                    (warning(other))
                    (button(&Command::Daily, "main", if tried.is_some() { "Go in again" } else { "Go in" }))
                }
            }
        },
    )
}

// Settings

pub fn settings(settings: &Settings, full_screen: Option<bool>) -> Html {
    let slider = |slider: Slider, name: &str, value: f32| {
        html! {
            label.slide {
                span { (name) }
                input type="range" min="0" max="100" step="5" value=((value * 100.0).round())
                    data-slide=(serde_json::to_string(&slider).unwrap_or_default());
            }
        }
    };
    let switch = |switch: Switch, on: bool, name: &str, text: &str| {
        html! {
            button.switch type="button" role="switch" aria-checked=(on.to_string()) data-do=(order(&Command::Flip(switch))) {
                span { strong { (name) } small { (text) } }
                i {}
            }
        }
    };
    sheet(
        "settings",
        "Settings",
        &html! {
            div.group {
                h2 { "Sound" }
                (slider(Slider::Music, "Music", settings.music))
                (slider(Slider::Effects, "Effects", settings.effects))
                (switch(Switch::Muted, settings.muted, "Quiet please", "Turns all sound off"))
            }
            div.group {
                h2 { "The table" }
                (switch(Switch::Fast, settings.fast, "In a hurry", "Everything happens faster"))
                (switch(Switch::Calm, settings.calm, "Steady hands", "Nothing shakes or flies"))
                (switch(Switch::Hints, settings.hints, "The Mother helps", "She explains things that are new. Turning this on makes her start again"))
            }
            @if let Some(on) = full_screen {
                div.group {
                    button.switch type="button" role="switch" aria-checked=(on.to_string()) data-do=(order(&Command::Fullscreen)) {
                        span { strong { "Full screen" } small { "Only the house, and nothing around it" } }
                        i {}
                    }
                }
            }
        },
    )
}

// Help

pub fn help() -> Html {
    sheet(
        "help",
        "How to play",
        &html! {
            section {
                h2 { "One turn" }
                ol.lesson {
                    li { (sign("heat")) div { strong { "Play cards" } " Cards cost Heat, and you have 3. Cards that you do not play stay in your hand." } }
                    li { (picture("rooms", "stove")) div { strong { "Cook" } " A dish goes on the stove. It is raw, then done, then burnt. Serving is free, and you choose when." } }
                    li { (sign("stoke")) div { strong { "Stoke the fire" } " Once in every turn, put a card into the fire and get 1 Heat." } }
                    li { (sign("hit")) div { strong { "Then they act" } " The signs over the guests show what they do now and what they do after that. The numbers are what really arrives." } }
                }
            }
            section {
                h2 { "Two ways out" }
                p { "Every guest leaves when it is beaten, and most of them also leave when they are full. A full guest tips. When a guest bites you, it is less hungry afterwards." }
                p { "When half of its health is gone, a guest is humble, and food counts double. Things that do not eat take half of the food as damage." }
            }
            section {
                h2 { "The house" }
                p { "Every floor is a deck of rooms. The house deals three doors in every hour. You open one, and the other two go back into the deck. After the last hour there is dinner, and the boss of the floor is waiting." }
                p { "At the end is the Hearth. You can put it out, or you can feed it." }
            }
            section {
                h2 { "Controls" }
                table.controls {
                    thead { tr { th { "" } th { "Touch and mouse" } th { "Keyboard" } th { "Controller" } } }
                    tbody {
                        (control("Look at a card", "Tap it", "1 to 9", "Stick or D-pad"))
                        (control("Play it", "Tap it again, or drag it", "The same key, or Enter", "Cross or A"))
                        (control("Into the fire", "Drag it to the fire", "F", "Square or X"))
                        (control("Serve a dish", "Tap the pan twice", "Shift and 1 to 4", "Cross or A"))
                        (control("End the turn", "Tap the button", "E", "Triangle or Y"))
                        (control("Put it back, menu", "Tap the \u{d7}", "Esc", "Circle or B, Options"))
                        (control("Jump around", "", "Tab", "L1 and R1"))
                        (control("Deck, sound", "In the bar", "D, M", "Create or View"))
                    }
                }
            }
            section {
                h2 { "Words" }
                dl.words {
                    @for (word, meaning) in WORDS { div { dt { (word) } dd { (meaning) } } }
                }
            }
        },
    )
}

fn control(what: &str, touch: &str, keys: &str, pad: &str) -> Html {
    html! { tr { th scope="row" { (what) } td { (touch) } td { (keys) } td { (pad) } } }
}

// The book

pub fn book(tab: Tab, progress: &Progress) -> Html {
    let tabs = [
        (Tab::Nights, "Nights"),
        (Tab::Cards, "Cards"),
        (Tab::Guests, "Guests"),
        (Tab::Tools, "Tools"),
    ];
    sheet(
        "book",
        "The book",
        &html! {
            div.tabs role="tablist" {
                @for (own, name) in tabs {
                    button type="button" role="tab" aria-selected=((own == tab).to_string()) data-do=(order(&Command::Open(Page::Book(own)))) { (name) }
                }
            }
            div data-key=(slug(tab)) class={ "leafs " (slug(tab)) } {
                @match tab {
                    Tab::Nights => (nights(progress)),
                    Tab::Cards => (cards(progress)),
                    Tab::Guests => (guests(progress)),
                    Tab::Tools => (tools(progress)),
                }
            }
        },
    )
}

fn nights(progress: &Progress) -> Html {
    html! {
        ul.facts {
            li { b { (progress.runs) } " nights" }
            li { b { (progress.wins) } " times to the end" }
            li { b { @if progress.put_out { "Yes" } @else { "Not yet" } } " put the fire out" }
            li { b { @if progress.fed { "Yes" } @else { "Not yet" } } " fed the Hearth" }
        }
        @if progress.nights.is_empty() {
            p.empty { "Nobody has gone in yet. The pages are clean, and the pencil is sharp." }
        } @else {
            ol.nights {
                @for night in &progress.nights {
                    li.won[night.won.is_some()] {
                        (cook_picture(night.cook))
                        div {
                            strong { (cook_and_stars(night.cook, night.stars)) " " (reached(night)) }
                            small {
                                (count(night.cards, "card")) ", " (count(night.tools.len(), "tool")) ", "
                                (night.tally.beaten) " beaten, " (night.tally.fed) " fed"
                                @if night.day.is_some() { ", dish of the day" }
                            }
                        }
                        span.by { @for guest in &night.guests { (guest_picture(*guest)) } }
                    }
                }
            }
        }
    }
}

fn cards(progress: &Progress) -> Html {
    let groups = CookId::ALL.map(Some).into_iter().chain([None]);
    html! {
        @for cook in groups {
            @let own: Vec<CardId> = CardId::all().filter(|id| id.def().cook == cook && (cook.is_some() || !matches!(id.def().kind, Kind::Mess | Kind::Find))).collect();
            @let seen = own.iter().filter(|id| progress.cards.contains(id)).count();
            section {
                h2 { @if let Some(cook) = cook { (cook.def().name) } @else { "The pantry" } small { (seen) " of " (own.len()) } }
                ul.cards {
                    @for id in own {
                        li {
                            @if progress.cards.contains(&id) { (card_still(&Card::new(0, id, None), "")) }
                            @else { div.card.unknown role="img" aria-label="Not seen yet" { (sign("unknown")) } }
                        }
                    }
                }
            }
        }
    }
}

fn guests(progress: &Progress) -> Html {
    let met = GuestId::all().filter(|guest| progress.met.contains(guest)).count();
    html! {
        p.count { (met) " of " (GuestId::all().count()) " guests met, " (progress.bosses()) " of 7 bosses" }
        ul.people {
            @for guest in GuestId::all() {
                @let def = guest.def();
                @let known = progress.met.contains(&guest);
                li.unknown[!known].boss[def.rank == Rank::Boss] {
                    (guest_picture(guest))
                    @if known {
                        strong { (def.name) }
                        p { (def.line) }
                        small { (def.health.0) @if def.health.1 != def.health.0 { " to " (def.health.1) } " health" @if def.hunger > 0 { ", hunger " (def.hunger) } @else { ", does not eat" } }
                    } @else { strong { "?" } (aloud("Not met yet")) }
                }
            }
        }
    }
}

fn tools(progress: &Progress) -> Html {
    html! {
        p.count { (progress.tools.len()) " of " (ToolId::ALL.len()) " tools found" }
        ul.tools {
            @for tool in ToolId::ALL {
                @let def = tool.def();
                @let known = progress.tools.contains(tool);
                li.unknown[!known] {
                    (picture("tools", &slug(tool)))
                    @if known { div { strong { (def.name) } p { (def.text) } small.line { (def.line) } } }
                    @else { div { strong { "?" } (aloud("Not found yet")) } }
                }
            }
        }
    }
}

// During a run

fn card_list(cards: &[Card], empty: &str) -> Html {
    html! {
        @if cards.is_empty() { p.empty { (empty) } }
        ul.cards.deck { @for card in cards { li { (card_still(card, "")) } } }
    }
}

pub fn deck(run: &Run) -> Html {
    let mut cards: Vec<Card> = run.deck.iter().copied().map(as_card).collect();
    cards.sort_by_key(|card| (card.def().kind, card.def().rarity, card.id));
    let title = format!("Your deck: {}", count(cards.len(), "card"));
    sheet("deck-page", &title, &card_list(&cards, "There is nothing left."))
}

pub fn pile(fight: &Fight, pile: Pile) -> Html {
    let (name, empty) = match pile {
        Pile::Draw => ("Draw pile", "Empty. The discard pile will be shuffled."),
        Pile::Discard => ("Discard pile", "Nothing yet."),
        Pile::Gone => ("Used up", "Nothing yet."),
        Pile::Hand => ("Your hand", "Nothing."),
    };
    let mut cards = fight.pile(pile).clone();
    if pile == Pile::Draw {
        // The order is a secret.
        cards.sort_by_key(|card| (card.def().kind, card.id));
    } else {
        cards.reverse();
    }
    let title = format!("{name}: {}", count(cards.len(), "card"));
    sheet("pile-page", &title, &card_list(&cards, empty))
}

pub fn house(run: &Run) -> Html {
    sheet(
        "house-page",
        "What is still in the house",
        &html! {
            p { "The house deals doors from these rooms. A room that you open is gone. After hour " (run.floor.hours()) " there is dinner with " strong { (run.boss.def().name) } "." }
            (rooms_left(run))
        },
    )
}

pub fn menu(run: &Run) -> Html {
    sheet(
        "menu",
        "A short break",
        &html! {
            p.where { (cook_and_stars(run.cook, run.stars)) " " (whereabouts(run.floor, run.hour)) }
            nav {
                (button(&Command::Back, "main", "Back to the table"))
                (button(&Command::Open(Page::Help), "", "How to play"))
                (button(&Command::Open(Page::Settings), "", "Settings"))
                (button(&Command::Leave, "", "To the front door"))
                (button(&Command::Open(Page::Quit), "danger", "Give up"))
            }
            p.line { "At the front door you can go on later, exactly from here." }
        },
    )
}

pub fn quit(run: &Run) -> Html {
    sheet(
        "quit",
        "Give up?",
        &html! {
            p { "The night ends here for " (run.cook.def().name) ", and it goes into the book." }
            nav {
                (button(&Command::Back, "main", "Stay"))
                (button(&Command::GiveUp, "danger", "Give up"))
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_bosses_are_in_the_house() {
        let bosses = GuestId::all().filter(|guest| guest.def().rank == Rank::Boss).count();
        assert_eq!(bosses, 7);
        assert_eq!(stars(3).into_string().matches('\u{2605}').count(), 3);
    }
}
