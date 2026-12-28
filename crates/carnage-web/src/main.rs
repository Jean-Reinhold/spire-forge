//! À la Carnage in the browser.
//!
//! The rules live in `carnage-core`. This crate shows them, plays their sound, reads the
//! controls and keeps what the player reached.

mod app;
mod audio;
mod awake;
mod flow;
mod hints;
mod input;
mod save;
mod show;
mod ui;

use wasm_bindgen::JsCast;

fn main() {
    console_error_panic_hook::set_once();
    if let Err(problem) = app::start() {
        report(&problem);
    }
}

/// Tells the player why the game cannot run. A blank page helps nobody.
fn report(problem: &str) {
    web_sys::console::error_1(&problem.into());
    let document = web_sys::window().and_then(|window| window.document());
    let notice = document.as_ref().and_then(|document| document.get_element_by_id("fatal"));
    if let Some(notice) = notice {
        if let Some(line) = notice.query_selector("[data-problem]").ok().flatten() {
            line.set_text_content(Some(problem));
        }
        if let Ok(notice) = notice.dyn_into::<web_sys::HtmlElement>() {
            notice.set_hidden(false);
        }
    }
}
