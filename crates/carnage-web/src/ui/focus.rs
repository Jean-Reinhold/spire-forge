//! Moves the focus between buttons in the direction of a key or a stick.

use wasm_bindgen::JsCast;
use web_sys::{Document, DomRect, Element, HtmlElement};

const STOPS: &str = "button:not([disabled]), input, a[href], [tabindex='0']";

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

/// The reach on both axes. A slider counts with its label, as one row.
fn place_of(stop: &HtmlElement) -> (Reach, Reach) {
    let row = stop.closest("label").ok().flatten();
    let rect =
        row.map_or_else(|| stop.get_bounding_client_rect(), |row| row.get_bounding_client_rect());
    ((rect.left(), rect.right()), (rect.top(), rect.bottom()))
}

/// Free space between two things on an axis. Things side by side have none.
fn gap(a: Reach, b: Reach) -> f64 {
    (a.0.max(b.0) - a.1.min(b.1)).max(0.0)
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
    let best = stops
        .iter()
        .filter(|stop| *stop != from)
        .filter_map(|stop| {
            let to = place_of(stop);
            let (dx, dy) = (middle(to.0) - middle(start.0), middle(to.1) - middle(start.1));
            let (wide, high) = (gap(start.0, to.0), gap(start.1, to.1));
            let (along, across) = if x == 0.0 { (high, wide) } else { (wide, high) };
            // Of several things at the same distance, the one straight ahead.
            let cost = along + across * 2.4 + (dx.abs() + dy.abs()) * 0.2;
            (dx * x + dy * y > 4.0).then_some((cost, stop))
        })
        .min_by(|(a, _), (b, _)| a.total_cmp(b));
    let Some((_, element)) = best else { return false };
    focus(element);
    let place = web_sys::ScrollIntoViewOptions::new();
    place.set_block(web_sys::ScrollLogicalPosition::Nearest);
    place.set_inline(web_sys::ScrollLogicalPosition::Nearest);
    element.scroll_into_view_with_scroll_into_view_options(&place);
    true
}
