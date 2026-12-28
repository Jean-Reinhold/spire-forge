//! Keyboard and controller, reduced to a few wishes. Mouse and touch press buttons directly.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    EventTarget, Gamepad, GamepadButton, GamepadMappingType, KeyboardEvent, PointerEvent,
};

const DEAD_ZONE: f32 = 0.24;

/// Seconds until a held direction moves the focus again, and between two more moves.
const FIRST_REPEAT: f32 = 0.42;
const NEXT_REPEAT: f32 = 0.11;

/// A wish that the interface handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wish {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    /// A card or a choice, counted from zero.
    Pick(u32),
    /// A burner, counted from zero.
    Burner(u32),
    /// The next or the last part of the table.
    Zone(i32),
    Fire,
    EndTurn,
    Back,
    Menu,
    Deck,
    Mute,
}

/// What the player last used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Device {
    Keys,
    /// A controller with letters on its buttons.
    Pad,
    /// A controller from Sony. It has a cross and a circle instead of A and B.
    PlayStation,
    #[default]
    Mouse,
    Touch,
}

/// What all controllers say in one frame. The player may hold any of them.
#[derive(Clone, Copy, Debug, Default)]
struct Pad {
    /// One bit for every button that is down, in the order of the standard layout.
    down: u32,
    /// The left stick and the directional buttons.
    lean: (f32, f32),
    /// The right stick, up and down.
    scroll: f32,
}

fn length((x, y): (f32, f32)) -> f32 {
    x.hypot(y)
}

impl Pad {
    fn read(gamepad: &Gamepad) -> Self {
        let axes = gamepad.axes();
        let axis = |index| axes.get(index).as_f64().unwrap_or(0.0) as f32;
        let buttons = gamepad.buttons();
        let down = (0..buttons.length().min(u32::BITS))
            .filter(|&index| buttons.get(index).unchecked_into::<GamepadButton>().pressed())
            .fold(0, |down, index| down | 1 << index);
        let held = |button: u32| (down >> button & 1) as f32;
        let stick = (axis(0), axis(1));
        let stick = if length(stick) > DEAD_ZONE { stick } else { (0.0, 0.0) };
        // Without the standard layout, this axis can be a trigger. That one rests at its end.
        let scroll = if is_standard(gamepad) { axis(3) } else { 0.0 };
        Self {
            down,
            lean: (held(15) - held(14) + stick.0, held(13) - held(12) + stick.1),
            scroll: if scroll.abs() > DEAD_ZONE { scroll } else { 0.0 },
        }
    }

    fn is_used(self) -> bool {
        self.down != 0 || self.lean != (0.0, 0.0) || self.scroll != 0.0
    }

    fn with(self, other: Self) -> Self {
        Self {
            down: self.down | other.down,
            lean: if length(other.lean) > length(self.lean) { other.lean } else { self.lean },
            scroll: if self.scroll == 0.0 { other.scroll } else { self.scroll },
        }
    }

    /// Where the controller moves the focus. A stick that trembles at the edge, or between
    /// two directions, stays with the `last` one.
    fn push(self, last: Option<Wish>) -> Option<Wish> {
        let (x, y) = self.lean;
        let edge = if last.is_some() { 0.4 } else { 0.6 };
        if length(self.lean) < edge {
            None
        } else if x.abs() > y.abs() * 1.3 {
            Some(if x > 0.0 { Wish::Right } else { Wish::Left })
        } else if y.abs() > x.abs() * 1.3 {
            Some(if y > 0.0 { Wish::Down } else { Wish::Up })
        } else {
            last
        }
    }
}

#[derive(Default)]
struct State {
    wishes: Vec<Wish>,
    device: Device,
}

pub struct Controls {
    state: Rc<RefCell<State>>,
    pad: Pad,
    /// Where the controller moves the focus, and the seconds until it does so again.
    push: Option<Wish>,
    repeat: f32,
}

/// Registers a listener for the lifetime of the page.
pub fn listen<E: JsCast + 'static>(
    target: &EventTarget,
    name: &str,
    passive: bool,
    mut handler: impl FnMut(E) + 'static,
) {
    let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        handler(event.unchecked_into());
    });
    let options = web_sys::AddEventListenerOptions::new();
    options.set_passive(passive);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        name,
        closure.as_ref().unchecked_ref(),
        &options,
    );
    closure.forget();
}

impl Controls {
    pub fn new(window: &web_sys::Window) -> Self {
        let state = Rc::new(RefCell::new(State::default()));
        listen_to_keys(window, &state);
        for name in ["pointerdown", "pointermove"] {
            let held = Rc::clone(&state);
            listen::<PointerEvent>(window, name, true, move |event| {
                // Browsers send empty moves when the page changes under the pointer.
                let moved = event.movement_x() != 0 || event.movement_y() != 0;
                if name == "pointerdown" || moved {
                    let mouse = event.pointer_type() == "mouse";
                    held.borrow_mut().device = if mouse { Device::Mouse } else { Device::Touch };
                }
            });
        }
        Self { state, pad: Pad::default(), push: None, repeat: 0.0 }
    }

    /// Reads the controllers. They have no events for buttons. Call once a frame.
    /// Returns true if the player pressed a button.
    pub fn poll(&mut self, navigator: &web_sys::Navigator, dt: f32) -> bool {
        let mut pad = Pad::default();
        let mut used = None;
        for gamepad in gamepads(navigator) {
            let now = Pad::read(&gamepad);
            pad = pad.with(now);
            if now.is_used() {
                used = Some(gamepad);
            }
        }
        let pressed = pad.down & !self.pad.down;
        let push = pad.push(self.push);
        let mut state = self.state.borrow_mut();
        self.repeat -= dt;
        if push != self.push || self.repeat <= 0.0 {
            self.repeat = if push == self.push { NEXT_REPEAT } else { FIRST_REPEAT };
            state.wishes.extend(push);
        }
        (self.pad, self.push) = (pad, push);
        if let Some(gamepad) = used.filter(|_| pressed != 0 || push.is_some()) {
            let sony = is_playstation(&gamepad.id());
            state.device = if sony { Device::PlayStation } else { Device::Pad };
        }
        for button in (0..u32::BITS).filter(|button| pressed >> button & 1 == 1) {
            state.wishes.extend(match button {
                // Cross, or A.
                0 => Some(Wish::Confirm),
                // Circle, or B.
                1 => Some(Wish::Back),
                // Square, or X.
                2 => Some(Wish::Fire),
                // Triangle, or Y.
                3 => Some(Wish::EndTurn),
                // L1 and L2.
                4 | 6 => Some(Wish::Zone(-1)),
                // R1 and R2.
                5 | 7 => Some(Wish::Zone(1)),
                // Create, or View.
                8 => Some(Wish::Deck),
                // Options, or Menu.
                9 => Some(Wish::Menu),
                _ => None,
            });
        }
        pressed != 0
    }

    pub fn wishes(&self) -> Vec<Wish> {
        std::mem::take(&mut self.state.borrow_mut().wishes)
    }

    /// How far the right stick of a controller leans down, from minus one to one.
    pub fn scroll(&self) -> f32 {
        self.pad.scroll
    }

    pub fn device(&self) -> Device {
        self.state.borrow().device
    }
}

fn listen_to_keys(window: &web_sys::Window, state: &Rc<RefCell<State>>) {
    let held = Rc::clone(state);
    listen::<KeyboardEvent>(window, "keydown", false, move |event| {
        if event.ctrl_key() || event.meta_key() || event.alt_key() {
            return;
        }
        let code = event.code();
        let digit = code
            .strip_prefix("Digit")
            .and_then(|digit| digit.parse::<u32>().ok())
            .and_then(|digit| digit.checked_sub(1));
        let wish = match code.as_str() {
            "ArrowUp" => Some(Wish::Up),
            "ArrowDown" => Some(Wish::Down),
            "ArrowLeft" => Some(Wish::Left),
            "ArrowRight" => Some(Wish::Right),
            "Escape" => Some(Wish::Back),
            "KeyE" => Some(Wish::EndTurn),
            "KeyF" => Some(Wish::Fire),
            "KeyD" => Some(Wish::Deck),
            "KeyM" => Some(Wish::Mute),
            "KeyP" => Some(Wish::Menu),
            _ if event.shift_key() => digit.map(Wish::Burner),
            _ => digit.map(Wish::Pick),
        };
        let mut state = held.borrow_mut();
        state.device = Device::Keys;
        // A slider moves itself with the arrow keys.
        let on_slider = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
            .is_some_and(|input| input.type_() == "range");
        let arrow = matches!(wish, Some(Wish::Up | Wish::Down | Wish::Left | Wish::Right));
        if on_slider && matches!(wish, Some(Wish::Left | Wish::Right)) {
            return;
        }
        if arrow {
            // The page must not scroll.
            event.prevent_default();
        }
        if let Some(wish) = wish
            && (arrow || !event.repeat())
        {
            state.wishes.push(wish);
        }
    });
}

/// The controllers that are connected. Some keyboards and mice claim to be one too. The
/// browser does not know their layout, so a real controller goes before them.
fn gamepads(navigator: &web_sys::Navigator) -> Vec<Gamepad> {
    let Ok(all) = navigator.get_gamepads() else { return Vec::new() };
    let mut pads: Vec<Gamepad> = all
        .iter()
        .filter_map(|pad| pad.dyn_into::<Gamepad>().ok())
        .filter(Gamepad::connected)
        .collect();
    if pads.iter().any(is_standard) {
        pads.retain(is_standard);
    }
    pads
}

fn is_standard(gamepad: &Gamepad) -> bool {
    gamepad.mapping() == GamepadMappingType::Standard
}

/// Chrome and Firefox name the maker by its number, Safari names the controller.
fn is_playstation(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    ["054c", "54c-", "dualsense", "dualshock", "playstation"].iter().any(|sign| id.contains(sign))
}
