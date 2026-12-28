//! Moves the focus between buttons in the direction of a key or a stick.

use wasm_bindgen::JsCast;
use web_sys::{Document, DomRect, Element, HtmlElement};

const STOPS: &str = "button:not([disabled]), input, a[href], [tabindex='0']";

/// Pixels that count as a small step to the side.
const BESIDE: f64 = 40.0;

/// Pixels that two things in different rows can overlap.
const OVERLAP: f64 = 8.0;

fn all(root: &Element, selector: &str) -> Vec<HtmlElement> {
    let Ok(list) = root.query_selector_all(selector) else { return Vec::new() };
    (0..list.length())
        .filter_map(|index| list.get(index)?.dyn_into::<HtmlElement>().ok())
        .filter(|element| element.get_client_rects().length() > 0)
        .collect()
}

/// Everything visible in `root` that can take the focus.
pub fn stops(root: &Element) -> Vec<HtmlElement> {
    all(root, STOPS)
}

/// Focuses the stop marked with `data-first`, or the best button to start with.
pub fn first(stops: &[HtmlElement]) {
    let marked = stops.iter().find(|stop| stop.has_attribute("data-first"));
    let good = |stop: &&HtmlElement| {
        let inside = |selector| stop.closest(selector).ok().flatten().is_some();
        inside(".choices, .hand") || (stop.class_list().contains("main") && !inside(".head"))
    };
    if let Some(target) = marked.or_else(|| stops.iter().find(good)).or(stops.first()) {
        focus(target);
    }
}

pub fn by_key(stops: &[HtmlElement], command: &str) -> bool {
    let found = stops.iter().find(|stop| stop.get_attribute("data-do").as_deref() == Some(command));
    if let Some(element) = found {
        focus(element);
    }
    found.is_some()
}

pub fn focus(element: &HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

pub fn press(document: &Document, stops: &[HtmlElement]) {
    match current(document, stops) {
        Some(element) => element.click(),
        None => first(stops),
    }
}

fn current<'a>(document: &Document, stops: &'a [HtmlElement]) -> Option<&'a HtmlElement> {
    let active: HtmlElement = document.active_element()?.dyn_into().ok()?;
    stops.iter().find(|stop| **stop == active)
}

/// Which card of the hand this is.
pub fn place_in_hand(element: &Element) -> Option<usize> {
    let hand = element.closest(".hand").ok().flatten()?;
    all(&hand, ".card").iter().position(|card| card.is_same_node(Some(element)))
}

/// The card at this place of the hand, or the last one.
pub fn hand_card(root: &Element, place: usize) -> Option<HtmlElement> {
    let mut cards = all(root, ".hand .card");
    let last = cards.len().checked_sub(1)?;
    Some(cards.swap_remove(place.min(last)))
}

/// Jumps to the next or the last part of the page.
pub fn jump(document: &Document, root: &Element, step: i32) {
    let zones: Vec<HtmlElement> =
        all(root, "[data-zone]").into_iter().filter(|zone| !stops(zone).is_empty()).collect();
    if zones.is_empty() {
        return;
    }
    let active = document.active_element();
    let here = active.and_then(|active| {
        let zone = active.closest("[data-zone]").ok().flatten()?;
        zones.iter().position(|own| own.is_same_node(Some(&zone)))
    });
    let count = zones.len() as i32;
    let next = here.map_or(0, |here| (here as i32 + step).rem_euclid(count));
    let stops = stops(&zones[next as usize]);
    let held =
        stops.iter().find(|stop| stop.get_attribute("aria-pressed").as_deref() == Some("true"));
    if let Some(target) = held.or(stops.first()) {
        focus(target);
    }
}

/// From where to where something reaches on one axis.
type Reach = (f64, f64);

/// The reach on both axes. A slider counts with its label, as one row. A card that has the
/// focus sticks out of the hand, and that part does not count.
fn place_of(stop: &HtmlElement) -> (Reach, Reach) {
    let around = |selector| stop.closest(selector).ok().flatten();
    let rect = around("label")
        .map_or_else(|| stop.get_bounding_client_rect(), |row| row.get_bounding_client_rect());
    let hand = around(".hand").map_or(f64::MIN, |hand| hand.get_bounding_client_rect().top());
    ((rect.left(), rect.right()), (rect.top().max(hand), rect.bottom()))
}

/// Free space between two things on an axis. Below zero, they overlap.
fn gap(a: Reach, b: Reach) -> f64 {
    a.0.max(b.0) - a.1.min(b.1)
}

fn middle(reach: Reach) -> f64 {
    f64::midpoint(reach.0, reach.1)
}

/// Goes to the closest button in a direction. Space across the direction counts more than
/// space along it, so that rows and columns hold together.
///
/// Returns false when the page has to move instead: there is no button on that side, or the
/// focused one has left the `view` on that side.
pub fn shift(
    document: &Document,
    stops: &[HtmlElement],
    (x, y): (f64, f64),
    view: &DomRect,
) -> bool {
    let Some(from) = current(document, stops) else {
        first(stops);
        return true;
    };
    let start = place_of(from);
    let (top, bottom) = start.1;
    if (y < 0.0 && bottom < view.top()) || (y > 0.0 && top > view.bottom()) {
        return false;
    }
    // From here on, the axis of the move comes first.
    let turn = |(wide, high): (Reach, Reach)| if x == 0.0 { (high, wide) } else { (wide, high) };
    let (start, step) = (turn(start), x + y);
    let closest = |fits: &dyn Fn(&HtmlElement, Reach, Reach) -> bool| {
        let others = stops.iter().filter(|stop| *stop != from);
        let costs = others.filter_map(|stop| {
            let (along, across) = turn(place_of(stop));
            let space = gap(start.0, along).max(0.0) + gap(start.1, across).max(0.0) * 2.4;
            // Of several things at the same distance, the one straight ahead.
            let far = (middle(along) - middle(start.0)).abs() * 0.2;
            let aside = (middle(across) - middle(start.1)).abs() * 0.5;
            fits(stop, along, across).then_some((space + far + aside, stop))
        });
        costs.min_by(|(a, _), (b, _)| a.total_cmp(b)).map(|(_, stop)| stop)
    };
    let is_beyond = |along: Reach| {
        if step > 0.0 { along.0 > start.0.1 - OVERLAP } else { along.1 < start.0.0 + OVERLAP }
    };
    let best = if x == 0.0 {
        closest(&|_, along, _| is_beyond(along))
    } else {
        let zone = from.closest("[data-zone]").ok().flatten();
        let row = |across| gap(start.1, across) < -OVERLAP;
        // First the next card or the next guest. They can overlap.
        let group = closest(&|stop, along, across| {
            zone.as_ref().is_some_and(|zone| zone.contains(Some(stop)))
                && row(across)
                && (middle(along) - middle(start.0)) * step > 4.0
        });
        // Then anything in the same row, and at last what is a little higher or lower.
        let near = |along, across| gap(start.1, across) < gap(start.0, along).max(BESIDE) * 2.0;
        group
            .or_else(|| closest(&|_, along, across| is_beyond(along) && row(across)))
            .or_else(|| closest(&|_, along, across| is_beyond(along) && near(along, across)))
    };
    let Some(element) = best else { return false };
    focus(element);
    let place = web_sys::ScrollIntoViewOptions::new();
    place.set_block(web_sys::ScrollLogicalPosition::Nearest);
    place.set_inline(web_sys::ScrollLogicalPosition::Nearest);
    element.scroll_into_view_with_scroll_into_view_options(&place);
    true
}
