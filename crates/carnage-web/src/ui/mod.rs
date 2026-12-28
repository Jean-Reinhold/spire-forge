//! The interface: HTML made in Rust from the state of the game.
//!
//! Every page is a function from the state to HTML, and [`morph`] brings the browser into that
//! shape. Buttons carry their command as JSON in `data-do`. One listener puts commands into a
//! queue, and the game takes them from there once a frame.

mod drag;
mod focus;
mod house;
mod morph;
mod motion;
mod pages;
mod parts;
mod table;
mod tips;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use carnage_core::fight::{Event, Fight};
use carnage_core::run::{Run, Stage};
use maud::{Html, html};
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement, HtmlInputElement};

pub use motion::Motion;

use crate::flow::{Command, Flow, Grip, Page};
use crate::hints;
use crate::input::{Device, Wish, listen};
use crate::save::Settings;
use parts::{aloud, order, picture, sauce_tip, sign, slug, tool_tip};
use table::Look;

/// What the page needs to know besides the flow.
#[derive(Clone, Copy, Default)]
pub struct Moment<'a> {
    /// The table a moment ago, while something still happens.
    pub table: Option<&'a Fight>,
    /// It is the turn of the guests, and the player has to wait.
    pub busy: bool,
    /// None if the browser has no such mode.
    pub full_screen: Option<bool>,
    /// Days since 1970.
    pub day: u32,
}

/// The layers of the page.
pub struct Shown {
    /// The picture behind everything.
    pub scene: &'static str,
    /// The title or the run.
    pub base: Html,
    /// What the Mother says.
    pub hint: Html,
    /// A page on top.
    pub page: Option<Html>,
}

pub fn content(flow: &Flow, settings: &Settings, now: Moment) -> Shown {
    let table = now.table.or_else(|| flow.fight());
    let base = match (&flow.run, table) {
        (Some(run), Some(fight)) => {
            table::table(run, fight, Look { grip: flow.grip, marks: &flow.marks, busy: now.busy })
        }
        (Some(run), None) => house::stage(run, flow),
        (None, _) => pages::title(flow, now.day),
    };
    let page = flow.page().and_then(|page| {
        Some(match (page, &flow.run) {
            (Page::Cooks, _) => {
                let saved = flow.vault.run();
                pages::cooks(flow.order, &flow.progress, saved.as_ref().map(|(run, _)| run))
            }
            (Page::Dish, _) => pages::dish(now.day, &flow.progress, flow.vault.run().as_ref()),
            (Page::Settings, _) => pages::settings(settings, now.full_screen),
            (Page::Help, _) => pages::help(),
            (Page::Book(tab), _) => pages::book(tab, &flow.progress),
            (Page::Deck, Some(run)) => pages::deck(run),
            (Page::Pile(pile), _) => pages::pile(table?, pile),
            (Page::House, Some(run)) => pages::house(run),
            (Page::Menu, Some(run)) => pages::menu(run),
            (Page::Quit, Some(run)) => pages::quit(run),
            (_, None) => return None,
        })
    });
    let hint = flow.hint().filter(|_| settings.hints && now.table.is_none());
    let hint = html! {
        @if let Some(hint) = hint {
            aside.mother.glass data-key={ "hint-" (slug(hint)) } data-at=(hints::anchor(hint)) {
                (picture("cooks", "mother"))
                p { (parts::rich(hints::text(hint))) }
                (parts::button(&Command::Understood(hint), "", "Thank you"))
            }
        }
    };
    Shown { scene: scene(flow), base, hint, page }
}

fn scene(flow: &Flow) -> &'static str {
    use carnage_core::content::guests::Floor;
    match flow.run.as_ref().map(|run| run.floor) {
        None => "title",
        Some(Floor::Cellar) => "cellar",
        Some(Floor::Kitchen) => "kitchen",
        Some(Floor::Hall) => "hall",
        Some(Floor::Hearth) => "hearth",
    }
}

/// The bar at the top of every page of a run.
fn run_bar(run: &Run, fight: Option<&Fight>, grip: Option<Grip>) -> Html {
    let (health, max) =
        fight.map_or((run.health, run.max), |fight| (fight.body.health, fight.body.max));
    let coins = match (&run.stage, fight) {
        // The run has its coins already, but the player still sees the end of the fight.
        (Stage::Loot(loot), Some(_)) => run.coins - loot.coins - loot.tips,
        _ => run.coins,
    };
    let sauces = fight.map_or(&run.sauces, |fight| &fight.sauces);
    let off = fight.and_then(table::is_asked);
    let hours = run.floor.hours();
    html! {
        header.top data-zone data-key="top" {
            p.purse {
                span.health { (sign("health")) b data-key={ "h" (health) } { (health) } small { "/" (max) } (aloud(" health")) }
                span.coins { (sign("coins")) b data-key={ "c" (coins) } { (coins) } (aloud(" coins")) }
            }
            ul.apron aria-label="Sauces" {
                @for (place, sauce) in sauces.iter().enumerate() {
                    li data-key={ "sauce" (place) } {
                        @if let Some(sauce) = sauce {
                            button type="button" data-do=(order(&Command::Take(Grip::Sauce(place)))) data-tip aria-disabled=[off]
                                aria-pressed=((grip == Some(Grip::Sauce(place))).to_string()) aria-label=(sauce.def().name)
                            {
                                (picture("sauces", &slug(sauce)))
                                (sauce_tip(*sauce))
                            }
                        } @else { i.free {} }
                    }
                }
            }
            ul.tools aria-label="Tools" {
                @for tool in &run.tools {
                    li data-tip data-tool=(slug(tool)) data-key={ "tool-" (slug(tool)) } tabindex="0" aria-label=(tool.def().name) {
                        (picture("tools", &slug(tool)))
                        (tool_tip(*tool))
                    }
                }
            }
            p.place {
                strong { (run.floor.name()) }
                small { @if run.hour > hours { "Dinner" } @else { "Hour " (run.hour) " of " (hours) } }
            }
            nav {
                button type="button" data-do=(order(&Command::Open(Page::Deck))) aria-label={ "Your deck, " (parts::count(run.deck.len(), "card")) } {
                    (sign("draw")) b data-key={ "deck" (run.deck.len()) } { (run.deck.len()) }
                }
                button type="button" data-do=(order(&Command::Open(Page::House))) aria-label="What is still in the house" { (picture("rooms", "guests")) }
                button.lines type="button" data-do=(order(&Command::Open(Page::Menu))) aria-label="Menu" { i {} i {} i {} }
            }
        }
    }
}

// The browser

pub struct Ui {
    document: Document,
    root: HtmlElement,
    scene: HtmlElement,
    stage: HtmlElement,
    hint: HtmlElement,
    page: HtmlElement,
    toasts: HtmlElement,
    queue: Rc<RefCell<Vec<Command>>>,
    /// The place in the hand that had the focus last.
    card: Rc<Cell<usize>>,
    pub motion: Motion,
    /// The name of the page on top when it was last drawn.
    top: Option<Page>,
}

pub fn element(document: &Document, id: &str) -> Result<HtmlElement, String> {
    document
        .get_element_by_id(id)
        .and_then(|element| element.dyn_into().ok())
        .ok_or_else(|| format!("the page has no #{id}"))
}

/// The nearest ancestor of the event target that matches a selector.
fn closest(event: &web_sys::Event, selector: &str) -> Option<Element> {
    event.target()?.dyn_into::<Element>().ok()?.closest(selector).ok()?
}

/// The command that a button carries.
fn command_of(button: &Element) -> Option<Command> {
    serde_json::from_str(&button.get_attribute("data-do")?).ok()
}

fn is_off(button: &Element) -> bool {
    button.get_attribute("aria-disabled").as_deref() == Some("true")
}

/// The place of a slider as a command.
fn slide_of(input: &HtmlInputElement) -> Option<Command> {
    let slider = serde_json::from_str(&input.get_attribute("data-slide")?).ok()?;
    Some(Command::Slide(slider, input.value_as_number() as f32 / 100.0))
}

impl Ui {
    pub fn new(document: &Document) -> Result<Self, String> {
        let root = element(document, "ui")?;
        let queue = Rc::new(RefCell::new(Vec::new()));
        let stage = element(document, "stage")?;
        let dropped = drag::watch(document, &root, &stage, &queue);

        let clicks = Rc::clone(&queue);
        listen::<web_sys::Event>(&root, "click", true, move |event| {
            // A card that was just dropped somewhere gets a click, too.
            if dropped.take() {
                return;
            }
            let Some(button) = closest(&event, "[data-do]").filter(|button| !is_off(button)) else {
                return;
            };
            clicks.borrow_mut().extend(command_of(&button));
        });
        let slides = Rc::clone(&queue);
        listen::<web_sys::Event>(&root, "input", true, move |event| {
            let input = event.target().and_then(|target| target.dyn_into().ok());
            slides.borrow_mut().extend(input.as_ref().and_then(slide_of));
        });
        // The sound of a button must not repeat while the pointer rests on it.
        for name in ["pointerover", "focusin"] {
            let touches = Rc::clone(&queue);
            let last = RefCell::new(None::<Element>);
            listen::<web_sys::Event>(&root, name, true, move |event| {
                let button = closest(&event, "button[data-do]");
                if button != *last.borrow() {
                    if button.as_ref().is_some_and(|button| !is_off(button)) {
                        touches.borrow_mut().push(Command::Touched);
                    }
                    *last.borrow_mut() = button;
                }
            });
        }
        let card = Rc::new(Cell::new(0));
        let last = Rc::clone(&card);
        listen::<web_sys::Event>(&stage, "focusin", true, move |event| {
            let place = closest(&event, ".hand .card").and_then(|own| focus::place_in_hand(&own));
            last.set(place.unwrap_or(last.get()));
        });
        tips::watch(document, &root)?;
        Ok(Self {
            scene: element(document, "scene")?,
            stage,
            hint: element(document, "hint")?,
            page: element(document, "page")?,
            toasts: element(document, "toasts")?,
            motion: Motion::new(document)?,
            document: document.clone(),
            root,
            queue,
            card,
            top: None,
        })
    }

    pub fn commands(&self) -> Vec<Command> {
        std::mem::take(&mut self.queue.borrow_mut())
    }

    /// Brings the page into a new shape. `events` say where cards come from and go to.
    pub fn show(&mut self, shown: Shown, page: Option<Page>, events: &[Event]) {
        tips::hide(&self.document);
        let focused = self.document.active_element();
        let place = focused.as_ref().and_then(focus::place_in_hand);

        let scene =
            html! { img data-key=(shown.scene) src={ "art/scenes/" (shown.scene) ".svg" } alt=""; };
        morph::morph(&self.scene, &scene.into_string());
        let before = self.motion.places(&self.stage);
        morph::morph(&self.stage, &shown.base.into_string());
        self.motion.fly(&self.stage, &before, events);
        self.motion.act_out(&self.stage, events);
        morph::morph(&self.hint, &shown.hint.into_string());
        let covered = shown.page.is_some();
        morph::morph(&self.page, &shown.page.map(Html::into_string).unwrap_or_default());
        self.page.set_hidden(!covered);
        let _ = self.stage.toggle_attribute_with_force("inert", covered);

        let turned = self.top != page;
        self.top = page;
        if turned && covered {
            self.scroller().set_scroll_top(0);
            focus::first(&self.stops());
        } else if self.document.active_element() != focused || turned {
            // What had the focus is gone. A card gives it to its neighbour.
            let next = place.and_then(|place| focus::hand_card(&self.stage, place));
            match next {
                Some(card) => focus::focus(&card),
                None => focus::first(&self.stops()),
            }
        } else if self.is_asked_elsewhere() {
            focus::first(&self.stops());
        }
    }

    /// There is a question on the table, and the focus is still behind it.
    fn is_asked_elsewhere(&self) -> bool {
        let question = self.stage.query_selector(".question").ok().flatten();
        let active = self.document.active_element();
        question.is_some_and(|question| !question.contains(active.as_deref()))
    }

    /// The layer that reacts now.
    fn front(&self) -> &HtmlElement {
        if self.page.hidden() { &self.stage } else { &self.page }
    }

    /// Everything in it that can take the focus.
    fn stops(&self) -> Vec<HtmlElement> {
        let front = self.front();
        // A question on the table comes before everything else there.
        if let Ok(Some(question)) = front.query_selector(".question") {
            return focus::stops(&question);
        }
        let mut stops = focus::stops(front);
        if front == &self.stage {
            stops.extend(focus::stops(&self.hint));
        }
        stops
    }

    /// Puts the focus on the button of a command, if the page has one.
    pub fn point_at(&self, command: &Command) {
        focus::by_key(&self.stops(), &order(command));
    }

    /// Puts the focus on the first guest, for a card that needs one.
    pub fn point_at_guests(&self) {
        let guests = self.stops().into_iter().find(|stop| {
            stop.has_attribute("data-who") && stop.get_attribute("disabled").is_none()
        });
        if let Some(guest) = guests {
            focus::focus(&guest);
        }
    }

    /// Puts the focus back into the hand, where it was last. At the stove it stays, because
    /// there can be more to serve.
    pub fn point_at_hand(&self) {
        let active = self.document.active_element();
        let stays = |active: Element| active.closest(".hand, .stove, .question").ok().flatten();
        if active.and_then(stays).is_none()
            && let Some(card) = focus::hand_card(&self.stage, self.card.get())
        {
            focus::focus(&card);
        }
    }

    /// The number of the card that has the focus.
    pub fn focused_card(&self) -> Option<u32> {
        self.document.active_element()?.get_attribute("data-card")?.parse().ok()
    }

    /// Moves the focus, the focused slider or the page, or presses the focused button.
    pub fn navigate(&self, wish: Wish) {
        let stops = self.stops();
        let (x, y) = match wish {
            Wish::Up => (0.0, -1.0),
            Wish::Down => (0.0, 1.0),
            Wish::Left => (-1.0, 0.0),
            Wish::Right => (1.0, 0.0),
            Wish::Confirm => return focus::press(&self.document, &stops),
            Wish::Zone(step) => return focus::jump(&self.document, self.front(), step),
            _ => return,
        };
        if x != 0.0 && self.push_slider(x) {
            return;
        }
        let view = self.front().get_bounding_client_rect();
        if !focus::shift(&self.document, &stops, (x, y), &view) {
            let jump = web_sys::ScrollToOptions::new();
            jump.set_top(y * view.height() * 0.4);
            jump.set_behavior(web_sys::ScrollBehavior::Smooth);
            self.scroller().scroll_by_with_scroll_to_options(&jump);
        }
    }

    /// Moves the focused slider by one step. The browser does that for keys, but not for a
    /// controller.
    fn push_slider(&self, steps: f64) -> bool {
        let focused = self.document.active_element();
        let Some(input) = focused.and_then(|element| element.dyn_into::<HtmlInputElement>().ok())
        else {
            return false;
        };
        let step: f64 = input.step().parse().unwrap_or(1.0);
        input.set_value_as_number(input.value_as_number() + steps * step);
        self.queue.borrow_mut().extend(slide_of(&input));
        true
    }

    /// The part of the front layer that scrolls.
    fn scroller(&self) -> Element {
        let front = self.front();
        let inner = front.query_selector(".content, main").ok().flatten();
        inner.unwrap_or_else(|| front.clone().into())
    }

    /// Scrolls the page, for the right stick of a controller.
    pub fn scroll(&self, pixels: f64) {
        self.scroller().scroll_by_with_x_and_y(0.0, pixels);
    }

    /// Presses the choice with this number.
    pub fn pick(&self, number: u32) {
        let all = self.front().query_selector_all(".choices > li").ok();
        let choice = all.and_then(|all| all.get(number)?.dyn_into::<Element>().ok());
        let button = choice.and_then(|choice| choice.query_selector("[data-do]").ok().flatten());
        if let Some(button) = button.and_then(|button| button.dyn_into::<HtmlElement>().ok()) {
            button.click();
        }
    }

    pub fn toast(&self, text: &str) {
        let Ok(line) = self.document.create_element("p") else { return };
        line.set_text_content(Some(text));
        let _ = self.toasts.append_child(&line);
        while self.toasts.child_element_count() > 3 {
            self.toasts.first_element_child().inspect(Element::remove);
        }
        let gone = line.clone();
        listen::<web_sys::Event>(&line, "animationend", true, move |_| gone.remove());
    }

    /// The style sheet shows the focus only to players who steer with it, and names the
    /// buttons of the controller that they hold.
    pub fn set_device(&self, device: Device) {
        self.mark(
            "data-device",
            match device {
                Device::Keys => "keys",
                Device::Pad => "pad",
                Device::PlayStation => "playstation",
                Device::Mouse => "mouse",
                Device::Touch => "touch",
            },
        );
    }

    /// Less movement, for the style sheet.
    pub fn set_calm(&mut self, calm: bool) {
        self.motion.calm = calm;
        self.mark("data-calm", if calm { "yes" } else { "no" });
    }

    fn mark(&self, name: &str, value: &str) {
        if self.root.get_attribute(name).as_deref() != Some(value) {
            let _ = self.root.set_attribute(name, value);
        }
    }
}
