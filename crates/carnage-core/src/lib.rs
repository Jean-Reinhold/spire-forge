//! The rules of À la Carnage: cards, fights and the way through the house.
//!
//! The crate has no clock, no global random numbers and no platform code. The same seed
//! and the same choices always give the same run. The browser, the bot and the tests all
//! drive it through the same types.

pub mod content;
pub mod fight;
pub mod progress;
pub mod rng;
pub mod run;
pub mod text;
