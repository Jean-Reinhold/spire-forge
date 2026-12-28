//! The pages between the fights: the lunch box, the doors, and what is behind them.

use carnage_core::content::cooks::CookId;
use carnage_core::content::fates::{Fate, Gift};
use carnage_core::content::guests::{Floor, GuestId};
use carnage_core::content::stories::End as StoryEnd;
use carnage_core::fight::Exit;
use carnage_core::progress::Unlocked;
use carnage_core::run::{
    Choice, End, Loot, NO_ROOM, Offer, Pick, Room, Run, Shop, SmallStove, Stage, Tale, Thing, Wish,
};
use carnage_core::text;
use maud::{Html, html};

use super::parts::{
    Ware, aloud, as_card, button, card_button, cook_picture, count, guest_picture, order, picture,
    rich, sign, slug, stars,
};
use super::run_bar;
use crate::flow::{Command, Flow, Grip, Page};

/// The page of the stage where the run is. Fights have their own.
pub fn stage(run: &Run, flow: &Flow) -> Html {
    if let Some(pick) = &run.pick {
        return pick_card(run, pick, flow.grip);
    }
    match &run.stage {
        Stage::Lunch(gifts) => lunch(run, gifts),
        Stage::Doors(doors) => self::doors(run, doors, flow.grip),
        Stage::Loot(loot) => self::loot(run, loot, flow.grip),
        Stage::Stove(stove) => small_stove(run, stove, flow.grip),
        Stage::Shop(shop) => self::shop(run, shop, flow.grip),
        Stage::Pantry(things) => pantry(run, things, flow.grip),
        Stage::Story(tale) => story(run, *tale, flow.grip),
        Stage::Over(end) => over(run, end, &flow.unlocked),
        // The table has a page of its own.
        Stage::Fight(_) => html! {},
    }
}

fn act(choice: Choice) -> Command {
    Command::Do(choice)
}

/// The frame of a room: the bar at the top, a sheet of glass, and the way out at the bottom.
fn room(run: &Run, class: &str, grip: Option<Grip>, content: &Html) -> Html {
    // A new hour is a new page, so it moves in.
    let key = format!("{class}-{}-{}", run.floor as u8, run.hour);
    html! {
        main class={ "room " (class) } data-key=(key) data-floor=(slug(run.floor)) {
            (run_bar(run, None, grip))
            (content)
            (open_bottle(run, grip))
        }
    }
}

/// A sauce that the player looks at outside of a fight.
fn open_bottle(run: &Run, grip: Option<Grip>) -> Html {
    let Some(Grip::Sauce(place)) = grip else { return html! {} };
    let Some(sauce) = run.sauces.get(place).copied().flatten() else { return html! {} };
    html! {
        aside.held data-key="held" data-for="sauce" {
            div.bottle {
                (picture("sauces", &slug(sauce)))
                strong { (sauce.def().name) }
                p { (rich(&text::sauce(sauce))) }
                p.line { (sauce.def().line) }
            }
            div.acts {
                @if run.can_drink(place) {
                    (button(&Command::Use, "main", "Drink it"))
                } @else if sauce.heals().is_some() {
                    p.why { "You are not hurt." }
                } @else {
                    p.why { "This is for a fight." }
                }
                (button(&Command::PourAway, "", "Pour it away"))
            }
            button.drop type="button" data-do=(order(&Command::Drop)) aria-label="Put it back" { "\u{d7}" }
        }
    }
}

// The lunch box

fn lunch(run: &Run, gifts: &[Gift]) -> Html {
    let name = run.cook.def().name;
    room(
        run,
        "lunch",
        None,
        &html! {
            section.sheet.glass {
                figure.host { (picture("cooks", "mother")) }
                div.words {
                    h1 { "The lunch box" }
                    p.says {
                        "\u{201c}So you are really going in, " (name) ". Then take something along. "
                        "One thing. The box is small.\u{201d}"
                    }
                    ul.gifts.choices {
                        @for (place, gift) in gifts.iter().enumerate() {
                            @let def = gift.def();
                            li {
                                button.ware type="button" data-do=(order(&act(Choice::Gift(place)))) {
                                    (gift_picture(*gift))
                                    span.body {
                                        strong { (def.name) }
                                        span.text { (fates(def.does)) }
                                        small.line { (def.line) }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
}

fn gift_picture(gift: Gift) -> Html {
    match gift {
        Gift::Loaf => picture("cards", "mothers-bread"),
        Gift::GoodSpoon => picture("cards", "silver-spoon"),
        Gift::SecondBreakfast => sign("health"),
        Gift::PinchOfSomething => picture("spices", "salt"),
        Gift::LittlePackets => picture("sauces", "ketchup"),
        Gift::HandMeDown => picture("tools", "tea-towel"),
        Gift::CleanApron => sign("gone"),
        Gift::Envelope => sign("coins"),
        Gift::RecipeCard => sign("draw"),
    }
}

fn fates(does: &[Fate]) -> Html {
    let all: Vec<String> = does.iter().map(|fate| fate.text()).collect();
    rich(&text::marked(&all.join(" ")))
}

// Doors

fn doors(run: &Run, doors: &[Room], grip: Option<Grip>) -> Html {
    let hours = run.floor.hours();
    let dinner = matches!(doors, [Room::Dinner(_)]);
    room(
        run,
        "doors",
        grip,
        &html! {
            header.when {
                h1 { (run.floor.name()) }
                p { @if run.hour == 1 { (run.floor.line()) } @else if dinner { "The bell rings. Everybody sits down." } @else { "Hour " (run.hour) " of " (hours) } }
            }
            ol.clock aria-label="The hours of this floor" {
                @for hour in 1..=hours {
                    li.past[hour < run.hour].here[hour == run.hour] { (aloud(&format!("Hour {hour}"))) }
                }
                li.dinner.here[dinner] {
                    (guest_picture(run.boss))
                    span { small { "Dinner" } (run.boss.def().name) }
                }
            }
            ul.frames.choices data-count=(doors.len()) {
                @for (place, door) in doors.iter().enumerate() {
                    li style={ "--i:" (place) } { (frame(place, door)) }
                }
            }
        },
    )
}

/// One door. The window in it shows who or what is inside.
fn frame(place: usize, door: &Room) -> Html {
    let class = match door {
        Room::Guests(_) => "guests",
        Room::Big(_) => "big",
        Room::Stove => "stove",
        Room::Shop => "shop",
        Room::Pantry => "pantry",
        Room::Story => "story",
        Room::Dinner(_) => "dinner",
    };
    let inside: Vec<GuestId> = match door {
        Room::Guests(guests) | Room::Big(guests) => guests.clone(),
        Room::Dinner(boss) => vec![*boss],
        _ => Vec::new(),
    };
    html! {
        button type="button" class={ "door " (class) } data-do=(order(&act(Choice::Door(place)))) {
            span.leaf {
                span.window data-count=(inside.len()) {
                    @if inside.is_empty() { (picture("rooms", class)) }
                    @for guest in &inside { (guest_picture(*guest)) }
                }
                span.sign { (picture("rooms", class)) }
                i.knob {}
            }
            span.body {
                strong { (door.name()) }
                @if !inside.is_empty() { span.who { (names(&inside)) } }
                span.text { (door.text()) }
            }
        }
    }
}

/// "Dill and Will", or "3 × Shrimp".
fn names(guests: &[GuestId]) -> String {
    let mut all: Vec<(GuestId, usize)> = Vec::new();
    for guest in guests {
        match all.iter_mut().find(|(own, _)| own == guest) {
            Some((_, count)) => *count += 1,
            None => all.push((*guest, 1)),
        }
    }
    let texts: Vec<String> = all
        .into_iter()
        .map(|(guest, count)| {
            let name = guest.def().name;
            if count == 1 { name.to_owned() } else { format!("{count} \u{d7} {name}") }
        })
        .collect();
    match texts.as_slice() {
        [all @ .., last] if !all.is_empty() => format!("{} and {last}", all.join(", ")),
        texts => texts.join(""),
    }
}

/// How many rooms of each kind are left, for the page that shows the house.
pub fn rooms_left(run: &Run) -> Html {
    let mut kinds: Vec<(&Room, usize)> = Vec::new();
    for room in &run.house {
        match kinds.iter_mut().find(|(own, _)| own.is_kind_of(room)) {
            Some((_, count)) => *count += 1,
            None => kinds.push((room, 1)),
        }
    }
    html! {
        ul.rooms {
            @for (room, count) in kinds {
                @let class = match room {
                    Room::Guests(_) => "guests",
                    Room::Big(_) => "big",
                    Room::Stove => "stove",
                    Room::Shop => "shop",
                    Room::Pantry => "pantry",
                    Room::Story => "story",
                    Room::Dinner(_) => "dinner",
                };
                li {
                    (picture("rooms", class))
                    b { (count) }
                    span { strong { (room.name()) } (room.text()) }
                }
            }
        }
    }
}

// After a fight

fn loot(run: &Run, loot: &Loot, grip: Option<Grip>) -> Html {
    let full = run.sauces.iter().all(Option::is_some);
    let nothing = loot.cards.is_empty()
        && loot.tools.is_empty()
        && loot.sauce.is_none()
        && loot.spice.is_none();
    room(
        run,
        "loot",
        grip,
        &html! {
            section.sheet.glass {
                h1 { "The table is empty" }
                p.coins {
                    @if loot.coins + loot.tips > 0 {
                        (sign("coins"))
                        b { "+" (loot.coins + loot.tips) }
                        " coins" @if loot.tips > 0 { small { " with " (loot.tips) " as a tip" } }
                    } @else {
                        "The guests left no coins."
                    }
                }
                @if !loot.tools.is_empty() {
                    @if loot.tools.len() > 1 { h2 { "Take one of them along" } }
                    ul.wares.choices {
                        @for (place, tool) in loot.tools.iter().enumerate() {
                            li data-key={ "t" (slug(tool)) } { (Ware::tool(*tool).button(&act(Choice::TakeTool(place)), false, &html! {})) }
                        }
                    }
                }
                @if loot.sauce.is_some() || loot.spice.is_some() {
                    ul.wares {
                        @if let Some(sauce) = loot.sauce {
                            li data-key="sauce" {
                                (Ware::sauce(sauce).button(&act(Choice::TakeSauce), full, &html! {
                                    @if full { small.why { "Your apron is full." } }
                                }))
                            }
                        }
                        @if let Some(spice) = loot.spice {
                            @let fits = run.has_card_for(Wish::Season(spice));
                            li data-key="spice" {
                                (Ware::spice(spice).button(&act(Choice::TakeSpice), !fits, &html! {
                                    @if !fits { small.why { "It fits on none of your cards." } }
                                }))
                            }
                        }
                    }
                }
                @if !loot.cards.is_empty() {
                    h2 { "Take a card" @if run.meal().is_some() { ", or eat what is left" } }
                    ul.cards.choices {
                        @for (place, card) in loot.cards.iter().enumerate() {
                            li data-key={ "card" (place) } { (card_button(&as_card(*card), None, &act(Choice::TakeCard(place)), false)) }
                        }
                    }
                    @if let Some(health) = run.meal() {
                        button.button.eat type="button" data-do=(order(&act(Choice::Eat))) {
                            (sign("health")) "Eat and heal " (health) " health"
                        }
                    }
                }
                footer { (button(&act(Choice::GoOn), if nothing { "main" } else { "" }, if nothing { "Go on" } else { "Leave the rest and go on" })) }
            }
        },
    )
}

// The small stove

fn small_stove(run: &Run, stove: &SmallStove, grip: Option<Grip>) -> Html {
    let health = run.rest();
    room(
        run,
        "small-stove",
        grip,
        &html! {
            section.sheet.glass {
                figure.host { (picture("rooms", "stove")) }
                div.words {
                    h1 { "The small stove" }
                    @if stove.used {
                        p.says { "It is still warm. It would like to be useful once more, but that was all." }
                        footer { (button(&act(Choice::GoOn), "main", "Go on")) }
                    } @else {
                        p.says { "It is the only one in the house that listens. It has enough fire for one thing." }
                        ul.wares.choices {
                            li {
                                button.ware type="button" data-do=(order(&act(Choice::Rest))) aria-disabled=[(health == 0).then_some("true")] {
                                    (sign("health"))
                                    span.body {
                                        strong { "Rest" }
                                        @if health > 0 {
                                            span.text { "Heal " (health) " health." }
                                            small.line { "Soup from a real pot." }
                                        } @else if run.health == run.max {
                                            small.why { "You are not hurt." }
                                        } @else {
                                            small.why { "Your Serving Hatch lets a draught in, and it is too cold to sit down." }
                                        }
                                    }
                                }
                            }
                            @for (place, spice) in stove.spices.iter().enumerate() {
                                li { (Ware::spice(*spice).button(&act(Choice::Season(place)), false, &html! {})) }
                            }
                        }
                        footer { (button(&act(Choice::GoOn), "", "Go on without it")) }
                    }
                }
            }
        },
    )
}

// Crumb's corner

fn price<T>(run: &Run, offer: &Offer<T>) -> Html {
    let price = run.price(offer.price);
    html! {
        span.price.poor[run.can_pay(offer.price).is_err()] {
            @if offer.sold { "Sold" } @else { (sign("coins")) (price) (aloud(" coins")) }
        }
    }
}

fn shop(run: &Run, shop: &Shop, grip: Option<Grip>) -> Html {
    let off = |price: i32, sold: bool| sold || run.can_pay(price).is_err();
    let fits = |wish: Wish| run.has_card_for(wish);
    let full = run.sauces.iter().all(Option::is_some);
    room(
        run,
        "shop",
        grip,
        &html! {
            section.sheet.glass {
                figure.host { (picture("cooks", "crumb")) }
                header {
                    h1 { "Crumb's corner" }
                    p.says {
                        @if run.coins < 30 { "\u{201c}Looking costs nothing. That suits you, I think.\u{201d}" }
                        @else { "\u{201c}All of this turned up. Please do not ask where.\u{201d}" }
                    }
                }
                ul.cards.shelf {
                    @for (place, offer) in shop.cards.iter().enumerate() {
                        li.sold[offer.sold] data-key={ "card" (place) } {
                            @let card = as_card(offer.what);

                            (card_button(&card, None, &act(Choice::BuyCard(place)), off(offer.price, offer.sold)))
                            (price(run, offer))
                        }
                    }
                }
                div.shelves {
                    ul.wares {
                        @for (place, offer) in shop.tools.iter().enumerate() {
                            li.sold[offer.sold] { (Ware::tool(offer.what).button(&act(Choice::BuyTool(place)), off(offer.price, offer.sold), &price(run, offer))) }
                        }
                    }
                    ul.wares {
                        @for (place, offer) in shop.sauces.iter().enumerate() {
                            li.sold[offer.sold] { (Ware::sauce(offer.what).button(&act(Choice::BuySauce(place)), full || off(offer.price, offer.sold), &price(run, offer))) }
                        }
                    }
                    ul.wares {
                        @for (place, offer) in shop.spices.iter().enumerate() {
                            @let useless = !offer.sold && !fits(Wish::Season(offer.what));
                            li.sold[offer.sold] {
                                (Ware::spice(offer.what).button(&act(Choice::BuySpice(place)), useless || off(offer.price, offer.sold), &html! {
                                    @if useless { small.why { "It fits on none of your cards." } } @else { (price(run, offer)) }
                                }))
                            }
                        }
                        li.sold[shop.removal.sold] {
                            @let off = off(shop.removal.price, shop.removal.sold) || !fits(Wish::Remove);
                            button.ware type="button" data-do=(order(&act(Choice::BuyRemoval))) aria-disabled=[off.then_some("true")] {
                                (sign("gone"))
                                span.body {
                                    strong { "Leave a card here" }
                                    span.text { "Remove a card from your deck." }
                                }
                                (price(run, &shop.removal))
                            }
                        }
                    }
                }
                @if full { p.why { "Your apron is full. Use a sauce or pour one away." } }
                footer { (button(&act(Choice::GoOn), "main", "Go on")) }
            }
        },
    )
}

// The pantry

fn pantry(run: &Run, things: &[Thing], grip: Option<Grip>) -> Html {
    room(
        run,
        "pantry",
        grip,
        &html! {
            section.sheet.glass {
                h1 { "The pantry" }
                p.says { "Three shelves, and one free hand." }
                ul.wares.choices {
                    @for (place, thing) in things.iter().enumerate() {
                        @let command = act(Choice::TakeThing(place));
                        li {
                            @match thing {
                                Thing::Tool(tool) => { (Ware::tool(*tool).button(&command, false, &html! {})) }
                                Thing::Spice(spice) => { (Ware::spice(*spice).button(&command, false, &html! {})) }
                                Thing::Card(card) => { (card_button(&as_card(*card), None, &command, false)) }
                                Thing::Coins(coins) => {
                                    button.ware type="button" data-do=(order(&command)) {
                                        (sign("coins"))
                                        span.body {
                                            strong { (coins) " coins" }
                                            small { "In a jar" }
                                            span.text { "Somebody wrote PEPPER on it." }
                                        }
                                    }
                                }
                                Thing::Sauces(one, two) => {
                                    @let free = run.sauces.iter().filter(|slot| slot.is_none()).count();
                                    button.ware type="button" data-do=(order(&command)) data-tip {
                                        span.pair { (picture("sauces", &slug(one))) (picture("sauces", &slug(two))) }
                                        span.body {
                                            strong { (one.def().name) " and " (two.def().name) }
                                            small { "Two sauces" }
                                            span.text { (rich(&text::sauce(*one))) " " (rich(&text::sauce(*two))) }
                                            @if free < 2 {
                                                small.why {
                                                    @if free == 0 { "Your apron is full. " } @else { "There is room for one. " }
                                                    "You get " (NO_ROOM) " coins for a sauce that does not fit."
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
}

// Stories

fn story(run: &Run, tale: Tale, grip: Option<Grip>) -> Html {
    let def = tale.id.def();
    room(
        run,
        "story",
        grip,
        &html! {
            section.sheet.glass {
                figure.host.open[tale.end.is_some()] { (picture("rooms", "story")) }
                div.words {
                    h1 { (def.title) }
                    @if let Some((answer, end)) = tale.end {
                        @let end = &def.answers[answer].ends[end];
                        p.says { (end.text) }
                        @if !end.does.is_empty() { p.does { (fates(end.does)) } }
                        footer {
                            (button(&act(Choice::GoOn), "main", if end.does.contains(&Fate::Fight) { "Stand up" } else { "Go on" }))
                        }
                    } @else {
                        p.says { (def.text) }
                        ul.answers.choices {
                            @for (place, answer) in def.answers.iter().enumerate() {
                                @let poor = answer.price() > run.coins;
                                li {
                                    button.answer type="button" data-do=(order(&act(Choice::Answer(place)))) aria-disabled=[poor.then_some("true")] {
                                        strong { (answer.label) }
                                        (ends(answer.ends))
                                        @if poor { small.why { "Not enough coins." } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
}

/// Everything that can come of an answer, with its chance.
fn ends(ends: &[StoryEnd]) -> Html {
    html! {
        @for end in ends {
            span.text {
                @if ends.len() > 1 { b.chance { (end.chance) "%" } " " }
                @if end.does.is_empty() { "Nothing happens." } @else { (fates(end.does)) }
            }
        }
    }
}

// A card for whatever was asked

fn pick_card(run: &Run, pick: &Pick, grip: Option<Grip>) -> Html {
    room(
        run,
        "pick",
        grip,
        &html! {
            section.sheet.glass {
                header {
                    @if let Wish::Season(spice) = pick.wish {
                        (picture("spices", &slug(spice)))
                        div { h1 { (pick.text()) } p { (rich(&text::marked(spice.text()))) } }
                    } @else {
                        div { h1 { (pick.text()) } }
                    }
                }
                ul.cards.deck {
                    @for (place, card) in run.deck.iter().enumerate() {
                        @let suits = run.suits(pick.wish, card);
                        @let shown = match pick.wish {
                            // What the card will be.
                            Wish::Season(spice) if suits => carnage_core::fight::DeckCard { spice: Some(spice), ..*card },
                            _ => *card,
                        };
                        li.unfit[!suits] data-key={ "d" (place) } {
                            (card_button(&as_card(shown), None, &act(Choice::Pick(place)), !suits))
                        }
                    }
                }
                @if pick.can_cancel() {
                    footer { (button(&act(Choice::Cancel), "", "Take none of them")) }
                }
            }
        },
    )
}

// The end

fn over(run: &Run, end: &End, unlocked: &[Unlocked]) -> Html {
    let name = run.cook.def().name;
    let tally = &run.tally;
    let (class, title, words) = match end.won {
        Some(Exit::Full) => (
            "fed",
            "The Hearth is full",
            format!(
                "It leans back and looks at {name} for a long time. Then it burns low, like a fire in \
                 a house where people live. Somebody opens a window. Somebody else has booked a table."
            ),
        ),
        Some(_) => (
            "put-out",
            "The fire is out",
            format!(
                "It is dark, and for the first time in a hundred years the house is cold. Everybody \
                 puts down their forks. {name} looks for a light switch. There is one. It works."
            ),
        ),
        None => (
            "fallen",
            "It smells of bread",
            format!(
                "The last thing that {name} hears is a chair being moved. Then it is warm, and \
                 the Mother says: \u{201c}Eat something first. The house will still be there tomorrow.\u{201d}"
            ),
        ),
    };
    let where_ = if run.hour > run.floor.hours() {
        format!("{}, at dinner", run.floor.name())
    } else {
        format!("{}, hour {}", run.floor.name(), run.hour)
    };
    html! {
        main class={ "over " (class) } data-key="over" data-floor=(slug(run.floor)) {
            section.sheet.glass {
                figure.host {
                    @if end.won.is_some() { (cook_picture(run.cook)) } @else { (picture("cooks", "mother")) }
                }
                div.words {
                    h1 { (title) }
                    p.says { (words) }
                    p.where { (cook_and_stars(run.cook, run.stars)) " " (where_) }
                    @if end.won.is_none() && !end.guests.is_empty() {
                        p.by { span { @for guest in &end.guests { (guest_picture(*guest)) } } "Beaten by " (names(&end.guests)) }
                    }
                    @for new in unlocked {
                        p.unlocked {
                            @match new {
                                Unlocked::Cook(cook) => { (cook_picture(*cook)) strong { (cook.def().name) ", " (cook.def().trade) } " would like to try it now." }
                                Unlocked::Stars(cook, number) => { (stars(*number)) strong { (cook.def().name) } " can go in with " (count(usize::from(*number), "star")) " now." }
                            }
                        }
                    }
                    dl.tally {
                        (fact(tally.beaten, "guests beaten"))
                        (fact(tally.fed, "guests fed"))
                        (fact(tally.done, "dishes done"))
                        (fact(tally.burnt, "dishes burnt"))
                        (fact(tally.turns, "turns"))
                        (fact(tally.lost, "health lost"))
                        (fact(tally.coins, "coins found"))
                        (fact(run.deck.len() as i32, "cards"))
                    }
                    footer {
                        (button(&Command::Again, "main", "Go in again"))
                        (button(&Command::Open(Page::Cooks), "", "Somebody else"))
                        (button(&Command::Leave, "", "To the front door"))
                    }
                }
            }
        }
    }
}

fn fact(number: i32, name: &str) -> Html {
    html! { div { dt { (name) } dd { (number) } } }
}

pub fn cook_and_stars(cook: CookId, number: u8) -> Html {
    html! { b { (cook.def().name) } @if number > 0 { " " (stars(number)) } }
}

/// Where a run is, in a few words.
pub fn whereabouts(floor: Floor, hour: u8) -> String {
    if hour > floor.hours() {
        format!("{}, dinner", floor.name())
    } else {
        format!("{}, hour {hour}", floor.name())
    }
}
