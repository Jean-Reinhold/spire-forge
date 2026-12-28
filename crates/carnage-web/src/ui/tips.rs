//! One tooltip for the whole page. It shows the `<template>` inside the element that has the
//! pointer or the focus.

use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement, HtmlTemplateElement};

use super::{closest, element, is_off};
use crate::input::listen;

const MARGIN: f64 = 8.0;

/// How far a card comes up out of the hand, as a part of its width.
const RISE: f64 = 0.78;

/// The interface while the player moves the focus with keys or a controller.
const STEERED: &str = "#ui:not([data-device=mouse], [data-device=touch])";

pub fn watch(document: &Document, root: &HtmlElement) -> Result<(), String> {
    let tip = element(document, "tip")?;
    for name in ["pointerover", "focusin"] {
        let tip = tip.clone();
        listen::<web_sys::Event>(root, name, true, move |event| {
            // A click moves the focus too, but only keys and a controller steer with it.
            let asked = name == "pointerover" || closest(&event, STEERED).is_some();
            // A finger that taps a button wants to press it, not to read about it.
            let taps = closest(&event, "#ui[data-device=touch]").is_some();
            let quiet = |owner: &Element| taps && owner.has_attribute("data-do") && !is_off(owner);
            match closest(&event, "[data-tip]").filter(|owner| asked && !quiet(owner)) {
                Some(owner) => show(&tip, &owner),
                None => tip.set_hidden(true),
            }
        });
    }
    let hidden = tip.clone();
    listen::<web_sys::Event>(root, "focusout", true, move |_| hidden.set_hidden(true));
    let hidden = tip;
    listen::<web_sys::Event>(root, "pointerdown", true, move |event| {
        if closest(&event, "[data-card]").is_some() {
            hidden.set_hidden(true);
        }
    });
    Ok(())
}

pub fn hide(document: &Document) {
    if let Ok(tip) = element(document, "tip") {
        tip.set_hidden(true);
    }
}

fn show(tip: &HtmlElement, owner: &Element) {
    // Only its own one: a guest holds marks that have theirs.
    let template = owner.query_selector(":scope > template").ok().flatten();
    let Some(template) = template.and_then(|node| node.dyn_into::<HtmlTemplateElement>().ok())
    else {
        tip.set_hidden(true);
        return;
    };
    tip.set_inner_html(&template.inner_html());
    tip.set_hidden(false);
    let near = owner.get_bounding_client_rect();
    let size = tip.get_bounding_client_rect();
    let Some(window) = web_sys::window() else { return };
    let page = |value: Result<wasm_bindgen::JsValue, _>| {
        value.ok().and_then(|value| value.as_f64()).unwrap_or(0.0)
    };
    let (wide, high) = (page(window.inner_width()), page(window.inner_height()));
    // On a page full of cards, a card is read next to it. Everything else has its tooltip above
    // or below, so that a hand hides neither the other cards nor the health of the guests.
    let in_hand = owner.closest(".hand").ok().flatten().is_some();
    let beside = owner.class_list().contains("card") && !in_hand;
    let (left, top) = if beside {
        let right = near.right() + MARGIN;
        let fits = right + size.width() + MARGIN <= wide;
        (if fits { right } else { near.left() - size.width() - MARGIN }, near.top())
    } else {
        // A card of the hand is about to come up, see style/hand.css.
        let rises = if in_hand { near.width() * RISE } else { 0.0 };
        let above = near.top() - rises - size.height() - MARGIN;
        let top = if above >= MARGIN { above } else { near.bottom() + MARGIN };
        (near.left() + (near.width() - size.width()) / 2.0, top)
    };
    let top = top.min(high - size.height() - MARGIN).max(MARGIN);
    let left = left.min(wide - size.width() - MARGIN).max(MARGIN);
    let style = tip.style();
    let _ = style.set_property("left", &format!("{left:.0}px"));
    let _ = style.set_property("top", &format!("{top:.0}px"));
}
