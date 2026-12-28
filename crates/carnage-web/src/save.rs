//! Progress, settings and the current run in the local storage of the browser.

use carnage_core::progress::Progress;
use carnage_core::run::Run;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use web_sys::{Navigator, Storage};

use crate::flow::Order;

pub const PROGRESS: &str = "carnage.progress";
const SETTINGS: &str = "carnage.settings";
const ORDER: &str = "carnage.order";
const RUN: &str = "carnage.run";
/// A copy of progress that this version cannot read.
const UNREADABLE: &str = "carnage.unreadable";
const PROBE: &str = "carnage.probe";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: f32,
    pub effects: f32,
    pub muted: bool,
    /// Less movement on the screen.
    pub calm: bool,
    /// Everything at the table happens faster.
    pub fast: bool,
    /// The Mother explains things that are new.
    pub hints: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { music: 0.6, effects: 0.8, muted: false, calm: false, fast: false, hints: true }
    }
}

/// Texts by their names. The browser has such a shelf, and a test brings its own.
pub trait Shelf {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&self, key: &str, text: &str);
    fn remove(&self, key: &str);
}

impl Shelf for Storage {
    fn get(&self, key: &str) -> Option<String> {
        self.get_item(key).ok()?
    }

    fn set(&self, key: &str, text: &str) {
        let _ = self.set_item(key, text);
    }

    fn remove(&self, key: &str) {
        let _ = self.remove_item(key);
    }
}

/// The run as it is stored.
#[derive(Deserialize)]
struct Stored {
    day: Option<u32>,
    run: Run,
}

#[derive(Serialize)]
struct Storing<'a> {
    day: Option<u32>,
    run: &'a Run,
}

pub struct Vault {
    shelf: Option<Box<dyn Shelf>>,
}

impl Vault {
    pub fn new(window: &web_sys::Window) -> Self {
        // Some private windows have a storage that refuses every write.
        let writes = |storage: &Storage| {
            storage.set_item(PROBE, "1").and_then(|()| storage.remove_item(PROBE)).is_ok()
        };
        let storage = window.local_storage().ok().flatten().filter(writes);
        Self { shelf: storage.map(|storage| Box::new(storage) as Box<dyn Shelf>) }
    }

    #[cfg(test)]
    pub fn on(shelf: impl Shelf + 'static) -> Self {
        Self { shelf: Some(Box::new(shelf)) }
    }

    /// False if the browser forgets everything when the page closes.
    pub fn works(&self) -> bool {
        self.shelf.is_some()
    }

    /// Asks the browser to keep the storage even when the disk gets full.
    pub fn protect(navigator: &Navigator) {
        // The answer does not change anything for the game.
        let _ = navigator.storage().persist();
    }

    fn read(&self, key: &str) -> Option<String> {
        self.shelf.as_ref()?.get(key)
    }

    fn write(&self, key: &str, text: &str) {
        if let Some(shelf) = &self.shelf {
            shelf.set(key, text);
        }
    }

    fn load<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        serde_json::from_str(&self.read(key)?).ok()
    }

    fn store(&self, key: &str, value: &impl Serialize) {
        if let Ok(text) = serde_json::to_string(value) {
            self.write(key, &text);
        }
    }

    pub fn progress(&self) -> Progress {
        let Some(text) = self.read(PROGRESS) else { return Progress::default() };
        serde_json::from_str(&text).unwrap_or_else(|_| {
            // The next save writes over it, so a copy stays behind.
            self.write(UNREADABLE, &text);
            Progress::default()
        })
    }

    pub fn keep_progress(&self, progress: &Progress) {
        self.store(PROGRESS, progress);
    }

    /// The saved settings, or none on the first visit.
    pub fn settings(&self) -> Option<Settings> {
        self.load(SETTINGS)
    }

    pub fn keep_settings(&self, settings: &Settings) {
        self.store(SETTINGS, settings);
    }

    /// Cook and stars of the last run.
    pub fn order(&self) -> Option<Order> {
        self.load(ORDER)
    }

    pub fn keep_order(&self, order: Order) {
        self.store(ORDER, &order);
    }

    /// The run that waits, and its day if it is a dish of the day. Its fight is not set up
    /// yet, see [`Run::restore`].
    pub fn run(&self) -> Option<(Run, Option<u32>)> {
        let Stored { day, run } = self.load(RUN)?;
        Some((run, day))
    }

    pub fn keep_run(&self, run: &Run, day: Option<u32>) {
        self.store(RUN, &Storing { day, run });
    }

    pub fn forget_run(&self) {
        if let Some(shelf) = &self.shelf {
            shelf.remove(RUN);
        }
    }
}
