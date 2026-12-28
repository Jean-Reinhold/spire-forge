//! Movement that a style sheet cannot do alone: cards that fly between hand and piles, numbers
//! that rise from a hit, and figures that lean into it.

use std::cell::Cell;
use std::collections::HashMap;

use carnage_core::content::cards::Pile;
use carnage_core::fight::{Event, Exit, Harm, Who};
use js_sys::{Array, Object, Reflect};
use maud::{Html, html};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, DomRect, Element, HtmlElement};

use super::element;
use super::parts::{picture, sign, slug, status_sign};
use crate::input::listen;

/// Milliseconds of a flight.
const FLIGHT: f64 = 330.0;
/// Between two cards that fly at the same time.
const NEXT: f64 = 65.0;

pub struct Motion {
    document: Document,
    /// Lies over everything and catches no pointer.
    sky: HtmlElement,
    /// Nothing shakes or flies.
    pub calm: bool,
    /// The guest that acts now.
    actor: Cell<Option<usize>>,
    /// Numbers that rise at the same time go to different sides.
    count: Cell<u32>,
}

/// Where the cards were before the page changed.
pub struct Places(HashMap<u32, (Element, DomRect)>);

/// One moment of a movement: names and values of styles.
type Frame<'a> = &'a [(&'a str, &'a str)];

struct Timing {
    ms: f64,
    delay: f64,
    easing: &'static str,
}

fn object(entries: &[(&str, JsValue)]) -> Object {
    let object = Object::new();
    for (name, value) in entries {
        let _ = Reflect::set(&object, &(*name).into(), value);
    }
    object
}

/// Plays a movement once. `then` comes after it.
fn animate(element: &Element, frames: &[Frame], timing: &Timing, then: Option<Element>) {
    let frames: Array = frames
        .iter()
        .map(|frame| {
            let entries: Vec<(&str, JsValue)> =
                frame.iter().map(|(name, value)| (*name, JsValue::from_str(value))).collect();
            object(&entries)
        })
        .collect();
    let options = object(&[
        ("duration", timing.ms.into()),
        ("delay", timing.delay.into()),
        ("easing", timing.easing.into()),
        ("fill", "backwards".into()),
    ]);
    // The bindings have this method only behind a flag.
    let method = Reflect::get(element, &"animate".into())
        .ok()
        .and_then(|method| method.dyn_into::<js_sys::Function>().ok());
    let playing = method.and_then(|method| method.call2(element, &frames, &options).ok());
    match (playing, then) {
        (Some(playing), Some(ghost)) => {
            let done = Closure::once_into_js(move || ghost.remove());
            let _ = Reflect::set(&playing, &"onfinish".into(), &done);
        }
        (None, Some(ghost)) => ghost.remove(),
        _ => {}
    }
}

fn center(rect: &DomRect) -> (f64, f64) {
    (rect.left() + rect.width() / 2.0, rect.top() + rect.height() / 2.0)
}

fn find(root: &Element, selector: &str) -> Option<Element> {
    root.query_selector(selector).ok().flatten()
}

fn name_of(who: Who) -> String {
    match who {
        Who::Cook => "cook".to_owned(),
        Who::Guest(guest) => guest.to_string(),
    }
}

/// Where a card comes from or goes to, as the selector of an element. An empty one means that
/// it appears or disappears where it is.
fn ways(events: &[Event]) -> HashMap<u32, (String, String)> {
    let pile = |pile: Pile| match pile {
        Pile::Hand => String::new(),
        pile => format!("[data-stack={}]", slug(pile)),
    };
    let mut ways: HashMap<u32, (String, String)> = HashMap::new();
    for event in events {
        match event {
            Event::Moved { card, from, to } => {
                let way = ways.entry(card.uid).or_default();
                if way.0.is_empty() {
                    way.0 = from.map(pile).unwrap_or_default();
                }
                if way.1.is_empty() {
                    way.1 = pile(*to);
                }
            }
            Event::Stoked(card) => {
                "[data-fire]".clone_into(&mut ways.entry(card.uid).or_default().1);
            }
            Event::PutOn { burner, card } => {
                ways.entry(card.uid).or_default().1 = format!("[data-burner='{burner}']");
            }
            _ => {}
        }
    }
    ways
}

impl Motion {
    pub fn new(document: &Document) -> Result<Self, String> {
        Ok(Self {
            sky: element(document, "sky")?,
            document: document.clone(),
            calm: false,
            actor: Cell::new(None),
            count: Cell::new(0),
        })
    }

    pub fn places(&self, root: &Element) -> Places {
        let mut places = HashMap::new();
        if !self.calm
            && let Ok(all) = root.query_selector_all("[data-card]")
        {
            for index in 0..all.length() {
                let card = all.get(index).and_then(|node| node.dyn_into::<Element>().ok());
                let number = card.as_ref().and_then(|card| card.get_attribute("data-card"));
                if let (Some(card), Some(Ok(uid))) = (card, number.map(|uid| uid.parse())) {
                    let rect = card.get_bounding_client_rect();
                    places.insert(uid, (card, rect));
                }
            }
        }
        Places(places)
    }

    /// Lets every card fly from its old place to its new one.
    pub fn fly(&self, root: &Element, before: &Places, events: &[Event]) {
        if self.calm {
            return;
        }
        let after = self.places(root);
        let ways = ways(events);
        let mut turn = 0.0;
        let mut news: Vec<(&u32, &(Element, DomRect))> = after.0.iter().collect();
        news.sort_by(|one, two| one.1.1.left().total_cmp(&two.1.1.left()));
        for (uid, (card, to)) in news {
            if let Some((_, from)) = before.0.get(uid) {
                Self::glide(card, from, to);
            } else {
                let way = ways.get(uid).map_or("[data-stack=draw]", |(from, _)| from);
                Self::arrive(root, card, to, way, turn * NEXT);
                turn += 1.0;
            }
        }
        for (uid, (card, from)) in before.0.iter().filter(|(uid, _)| !after.0.contains_key(uid)) {
            let way = ways.get(uid).map_or("", |(_, to)| to);
            self.depart(root, card, from, way);
        }
    }

    /// From one place on the page to another.
    fn glide(card: &Element, from: &DomRect, to: &DomRect) {
        let ((ax, ay), (bx, by)) = (center(from), center(to));
        let (dx, dy) = (ax - bx, ay - by);
        if dx.hypot(dy) < 6.0 || to.width() < 1.0 {
            return;
        }
        let start = format!("{dx:.0}px {dy:.0}px");
        let size = format!("{:.3}", from.width() / to.width());
        animate(
            card,
            &[&[("translate", &start), ("scale", &size)], &[("translate", "0 0"), ("scale", "1")]],
            &Timing { ms: FLIGHT * 0.8, delay: 0.0, easing: "cubic-bezier(.2,.8,.3,1)" },
            None,
        );
    }

    fn arrive(root: &Element, card: &Element, to: &DomRect, way: &str, delay: f64) {
        let source = (!way.is_empty()).then(|| find(root, way)).flatten();
        let timing = Timing { ms: FLIGHT, delay, easing: "cubic-bezier(.2,.9,.3,1.1)" };
        let Some(source) = source else {
            let frames: &[Frame] = &[&[("scale", ".4"), ("opacity", "0")], &[("scale", "1")]];
            animate(card, frames, &timing, None);
            return;
        };
        let ((ax, ay), (bx, by)) = (center(&source.get_bounding_client_rect()), center(to));
        let start = format!("{:.0}px {:.0}px", ax - bx, ay - by);
        let frames: &[Frame] = &[
            &[("translate", &start), ("scale", ".25"), ("rotate", "-25deg")],
            &[("translate", "0 0"), ("scale", "1"), ("rotate", "0deg")],
        ];
        animate(card, frames, &timing, None);
    }

    /// The card is gone from the page, so a copy of it flies.
    fn depart(&self, root: &Element, card: &Element, from: &DomRect, way: &str) {
        let Some(ghost) = self.ghost(card, from) else { return };
        let goal = (!way.is_empty()).then(|| find(root, way)).flatten();
        let timing = Timing { ms: FLIGHT * 1.1, delay: 0.0, easing: "cubic-bezier(.5,0,.7,.6)" };
        let Some(goal) = goal else {
            let frames: &[Frame] = &[
                &[("translate", "0 0"), ("opacity", "1")],
                &[("translate", "0 -40px"), ("scale", "1.1"), ("opacity", "0")],
            ];
            animate(&ghost, frames, &timing, Some(ghost.clone()));
            return;
        };
        let ((ax, ay), (bx, by)) = (center(from), center(&goal.get_bounding_client_rect()));
        let end = format!("{:.0}px {:.0}px", bx - ax, by - ay);
        let frames: &[Frame] = &[
            &[("translate", "0 0"), ("scale", "1"), ("opacity", "1")],
            &[("translate", &end), ("scale", ".2"), ("rotate", "35deg"), ("opacity", ".7")],
        ];
        animate(&ghost, frames, &timing, Some(ghost.clone()));
    }

    /// A copy of an element that lies at a fixed place over the page.
    fn ghost(&self, source: &Element, at: &DomRect) -> Option<Element> {
        let ghost: HtmlElement = source.clone_node_with_deep(true).ok()?.dyn_into().ok()?;
        let _ = ghost.class_list().add_1("ghost");
        let _ = ghost.remove_attribute("data-do");
        let style = ghost.style();
        for (name, value) in
            [("left", at.left()), ("top", at.top()), ("width", at.width()), ("height", at.height())]
        {
            let _ = style.set_property(name, &format!("{value:.1}px"));
        }
        self.sky.append_child(&ghost).ok()?;
        Some(ghost.into())
    }

    // What happens at the table

    /// Shows the events of one beat. Call it when the page has its new shape.
    pub fn act_out(&self, root: &Element, events: &[Event]) {
        for event in events {
            self.act_one(root, event);
        }
    }

    fn act_one(&self, root: &Element, event: &Event) {
        let number =
            |amount: i32| format!("{}{}", if amount > 0 { "+" } else { "\u{2212}" }, amount.abs());
        match event {
            Event::TurnBegins(turn) if *turn > 1 => {
                self.actor.set(None);
                self.banner("Your turn");
            }
            Event::TurnEnds => self.banner("They act"),
            Event::GuestActs(guest) => {
                self.actor.set(Some(*guest));
                self.lean(root, Who::Guest(*guest), "-14px 0");
            }
            Event::Played { target: Some(_), .. } => self.lean(root, Who::Cook, "16px 0"),
            Event::Struck { to, harm, lost, blocked } => {
                if *lost > 0 {
                    self.rise(root, *to, "hurt", &html! { (number(-lost)) });
                    self.shake(
                        root,
                        *to,
                        if *harm == Harm::Loss { 3.0 } else { f64::from(*lost).min(24.0) },
                    );
                } else if *blocked > 0 {
                    self.rise(root, *to, "blocked", &html! { (sign("block")) "held" });
                }
            }
            Event::NoEffect(who) => self.rise(root, *who, "blocked", &html! { "no effect" }),
            Event::Fed(guest, food) => {
                let who = Who::Guest(*guest);
                self.rise(root, who, "fed", &html! { (sign("hunger")) (food) });
                self.chew(root, who);
            }
            Event::Healed(who, health) => {
                self.rise(root, *who, "healed", &html! { (sign("health")) (number(*health)) });
            }
            Event::GotBlock(who, amount) => {
                self.rise(root, *who, "blocked", &html! { (sign("block")) (number(*amount)) });
            }
            Event::Status(who, status, amount) if *amount > 0 => {
                let class = if status.def().bad { "bad" } else { "good" };
                self.rise(root, *who, class, &html! { (status_sign(*status)) (number(*amount)) });
            }
            Event::Served { burner, target, .. } => self.serve(root, *burner, *target),
            Event::Taken { burner, by } => self.serve(root, *burner, Some(*by)),
            Event::Moved { card, from: None, to: to @ (Pile::Draw | Pile::Discard) }
                if self.actor.get().is_some() =>
            {
                self.throw_mess(root, &slug(card.id), *to);
            }
            Event::PileFell => self.shake(root, Who::Cook, 24.0),
            Event::Coins(coins) if *coins > 0 => {
                self.rise(root, Who::Cook, "coins", &html! { (sign("coins")) (number(*coins)) });
            }
            Event::GuestLeaves(guest, exit) => {
                let words = match exit {
                    Exit::Beaten => "beaten",
                    Exit::Full => "full",
                    Exit::Broken => "broken",
                };
                self.rise(root, Who::Guest(*guest), "leaves", &html! { (words) });
            }
            Event::TierFalls(guest) => self.shake(root, Who::Guest(*guest), 24.0),
            Event::ToolWorks(tool) => {
                if let Some(tool) = find(root, &format!(".tools [data-tool={}]", slug(tool))) {
                    let frames: &[Frame] = &[
                        &[("scale", "1")],
                        &[("scale", "1.5"), ("rotate", "-8deg")],
                        &[("scale", "1")],
                    ];
                    animate(
                        &tool,
                        frames,
                        &Timing { ms: 420.0, delay: 0.0, easing: "ease-out" },
                        None,
                    );
                }
            }
            _ => {}
        }
    }

    fn figure(root: &Element, who: Who) -> Option<Element> {
        find(root, &format!("[data-who='{}'] .figure", name_of(who)))
    }

    /// A number or a word that rises from somebody and fades.
    fn rise(&self, root: &Element, who: Who, class: &str, content: &Html) {
        let Some(figure) = Self::figure(root, who) else { return };
        let Ok(line) = self.document.create_element("b") else { return };
        let count = self.count.replace(self.count.get().wrapping_add(1)) % 3;
        let (x, y) = center(&figure.get_bounding_client_rect());
        let x = x + (f64::from(count) - 1.0) * 26.0;
        line.set_class_name(&format!("rise {class}"));
        let _ = line.set_attribute("style", &format!("left:{x:.0}px;top:{y:.0}px"));
        line.set_inner_html(&content.clone().into_string());
        let _ = self.sky.append_child(&line);
        let gone = line.clone();
        listen::<web_sys::Event>(&line, "animationend", true, move |_| gone.remove());
    }

    fn banner(&self, text: &str) {
        let Ok(line) = self.document.create_element("p") else { return };
        line.set_class_name("banner");
        line.set_text_content(Some(text));
        let _ = self.sky.append_child(&line);
        let gone = line.clone();
        listen::<web_sys::Event>(&line, "animationend", true, move |_| gone.remove());
    }

    /// Somebody moves towards the other side and back.
    fn lean(&self, root: &Element, who: Who, by: &str) {
        if let Some(figure) = Self::figure(root, who).filter(|_| !self.calm) {
            let frames: &[Frame] =
                &[&[("translate", "0 0")], &[("translate", by)], &[("translate", "0 0")]];
            animate(&figure, frames, &Timing { ms: 300.0, delay: 0.0, easing: "ease-out" }, None);
        }
    }

    fn shake(&self, root: &Element, who: Who, force: f64) {
        let Some(figure) = Self::figure(root, who).filter(|_| !self.calm) else { return };
        let far = 5.0 + force * 0.6;
        let (left, right) = (format!("{:.0}px 0", -far), format!("{:.0}px 0", far * 0.7));
        let frames: &[Frame] = &[
            &[("translate", "0 0"), ("filter", "brightness(2.2)")],
            &[("translate", &left), ("filter", "brightness(1.5)")],
            &[("translate", &right), ("filter", "brightness(1)")],
            &[("translate", "0 0")],
        ];
        animate(&figure, frames, &Timing { ms: 260.0, delay: 0.0, easing: "ease-out" }, None);
    }

    fn chew(&self, root: &Element, who: Who) {
        if let Some(figure) = Self::figure(root, who).filter(|_| !self.calm) {
            let frames: &[Frame] = &[
                &[("scale", "1 1")],
                &[("scale", "1.08 .9")],
                &[("scale", ".97 1.05")],
                &[("scale", "1.05 .94")],
                &[("scale", "1 1")],
            ];
            animate(
                &figure,
                frames,
                &Timing { ms: 420.0, delay: 0.0, easing: "ease-in-out" },
                None,
            );
        }
    }

    /// The dish flies from the stove to a guest, or to all of them at once.
    fn serve(&self, root: &Element, burner: usize, target: Option<usize>) {
        if self.calm {
            return;
        }
        let goal = match target {
            Some(guest) => Self::figure(root, Who::Guest(guest)),
            None => find(root, ".guests"),
        };
        let (Some(stove), Some(goal)) = (find(root, &format!("[data-burner='{burner}']")), goal)
        else {
            return;
        };
        let Ok(plate) = self.document.create_element("div") else { return };
        plate.set_class_name("served");
        plate.set_inner_html(&picture("rooms", "story").into_string());
        let from = center(&stove.get_bounding_client_rect());
        let to = center(&goal.get_bounding_client_rect());
        self.throw(&plate, from, to, 340.0);
    }

    /// A guest throws a useless card into a pile.
    fn throw_mess(&self, root: &Element, name: &str, pile: Pile) {
        let from = self.actor.get().and_then(|guest| Self::figure(root, Who::Guest(guest)));
        let to = find(root, &format!("[data-stack={}]", slug(pile)));
        let (Some(from), Some(to), false) = (from, to, self.calm) else { return };
        let Ok(mess) = self.document.create_element("div") else { return };
        mess.set_class_name("served mess");
        mess.set_inner_html(&picture("cards", name).into_string());
        let from = center(&from.get_bounding_client_rect());
        self.throw(&mess, from, center(&to.get_bounding_client_rect()), 480.0);
    }

    fn throw(&self, thing: &Element, from: (f64, f64), to: (f64, f64), ms: f64) {
        let place = format!("left:{:.0}px;top:{:.0}px", from.0, from.1);
        let _ = thing.set_attribute("style", &place);
        let _ = self.sky.append_child(thing);
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let half = format!("{:.0}px {:.0}px", dx * 0.5, dy * 0.5 - 70.0);
        let end = format!("{dx:.0}px {dy:.0}px");
        let frames: &[Frame] = &[
            &[("translate", "0 0"), ("scale", ".7"), ("rotate", "0deg")],
            &[("translate", &half), ("scale", "1.1"), ("rotate", "12deg")],
            &[("translate", &end), ("scale", ".6"), ("rotate", "24deg")],
        ];
        animate(
            thing,
            frames,
            &Timing { ms, delay: 0.0, easing: "ease-in-out" },
            Some(thing.clone()),
        );
    }
}
