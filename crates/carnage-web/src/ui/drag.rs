//! Dragging a card or a pan to a guest, into the fire, or just onto the table.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement, PointerEvent};

use super::closest;
use crate::flow::Command;
use crate::input::listen;

/// Pixels until a press becomes a drag.
const SLACK: f64 = 9.0;

/// Cards and pans, unless a question lies over them.
const THINGS: &str = ":is(.hand .card, .burner[data-do]):not([aria-disabled='true'])";

/// Something that follows the pointer.
struct Dragged {
    pointer: i32,
    from: (f64, f64),
    element: HtmlElement,
    moving: bool,
}

/// Where it can be dropped.
enum Target {
    Guest(usize, Element),
    Fire(Element),
    Table,
}

fn number(element: &Element, name: &str) -> Option<usize> {
    element.get_attribute(name)?.parse().ok()
}

/// Watches the table. The answer is true once after a drop, because the browser sends a click
/// behind it that means nothing.
pub fn watch(
    document: &Document,
    root: &HtmlElement,
    stage: &HtmlElement,
    queue: &Rc<RefCell<Vec<Command>>>,
) -> Rc<Cell<bool>> {
    let dropped = Rc::new(Cell::new(false));
    let held: Rc<RefCell<Option<Dragged>>> = Rc::default();

    let own = Rc::clone(&held);
    let clicks = Rc::clone(&dropped);
    listen::<PointerEvent>(stage, "pointerdown", true, move |event| {
        clicks.set(false);
        let thing = closest(&event, THINGS);
        let Some(element) = thing.and_then(|thing| thing.dyn_into::<HtmlElement>().ok()) else {
            return;
        };
        if event.button() == 0 && own.borrow().is_none() {
            let from = (f64::from(event.client_x()), f64::from(event.client_y()));
            let pointer = event.pointer_id();
            *own.borrow_mut() = Some(Dragged { pointer, from, element, moving: false });
        }
    });

    let own = Rc::clone(&held);
    let (page, top) = (document.clone(), root.clone());
    listen::<PointerEvent>(root, "pointermove", true, move |event| {
        let mut own = own.borrow_mut();
        let Some(dragged) = own.as_mut().filter(|own| own.pointer == event.pointer_id()) else {
            return;
        };
        let (x, y) = (f64::from(event.client_x()), f64::from(event.client_y()));
        let (dx, dy) = (x - dragged.from.0, y - dragged.from.1);
        if !dragged.moving {
            if dx.hypot(dy) < SLACK {
                return;
            }
            dragged.moving = true;
            let aims = dragged.element.has_attribute("data-aims");
            let _ = dragged.element.class_list().add_1("dragged");
            let _ = top.set_attribute("data-dragging", if aims { "aims" } else { "free" });
        }
        let _ = dragged.element.style().set_property("translate", &format!("{dx:.0}px {dy:.0}px"));
        mark(&page, target(&page, x, y).as_ref());
    });

    let own = held;
    let (page, top) = (document.clone(), root.clone());
    let (clicks, commands) = (Rc::clone(&dropped), Rc::clone(queue));
    for name in ["pointerup", "pointercancel"] {
        let (own, clicks, commands) = (Rc::clone(&own), Rc::clone(&clicks), Rc::clone(&commands));
        let (page, top) = (page.clone(), top.clone());
        listen::<PointerEvent>(root, name, true, move |event| {
            let ends = |own: &mut Dragged| own.pointer == event.pointer_id();
            let Some(dragged) = own.borrow_mut().take_if(ends) else { return };
            if !dragged.moving {
                return;
            }
            // The dragged thing lets the pointer through only until its class is gone.
            let place = (f64::from(event.client_x()), f64::from(event.client_y()));
            let target = target(&page, place.0, place.1).filter(|_| name == "pointerup");
            clicks.set(name == "pointerup");
            let _ = dragged.element.class_list().remove_1("dragged");
            let _ = dragged.element.style().remove_property("translate");
            let _ = top.remove_attribute("data-dragging");
            mark(&page, None);
            if let Some(target) = target {
                commands.borrow_mut().extend(command(&dragged.element, &target));
            }
        });
    }
    dropped
}

/// What lies under the pointer. The dragged thing itself lets it through.
fn target(document: &Document, x: f64, y: f64) -> Option<Target> {
    let under = document.element_from_point(x as f32, y as f32)?;
    let near = |selector: &str| under.closest(selector).ok().flatten();
    if let Some(guest) = near(".guest:not([disabled])") {
        return Some(Target::Guest(number(&guest, "data-who")?, guest));
    }
    if let Some(fire) = near("[data-fire]") {
        return Some(Target::Fire(fire));
    }
    // Back into the hand means that nothing happens.
    let hand = document.query_selector(".hand").ok().flatten()?.get_bounding_client_rect();
    (y < hand.top()).then_some(Target::Table)
}

/// Shows where the thing would land.
fn mark(document: &Document, target: Option<&Target>) {
    if let Ok(Some(old)) = document.query_selector("[data-over]") {
        let _ = old.remove_attribute("data-over");
    }
    if let Some(Target::Guest(_, element) | Target::Fire(element)) = target {
        let _ = element.set_attribute("data-over", "");
    }
}

fn command(element: &Element, target: &Target) -> Option<Command> {
    let guest = match target {
        Target::Guest(guest, _) => Some(*guest),
        _ => None,
    };
    if let Some(card) = number(element, "data-card") {
        return Some(match target {
            Target::Fire(_) => Command::Stoke(card as u32),
            _ => Command::Play(card as u32, guest),
        });
    }
    let burner = number(element, "data-burner")?;
    (!matches!(target, Target::Fire(_))).then_some(Command::Serve(burner, guest))
}
