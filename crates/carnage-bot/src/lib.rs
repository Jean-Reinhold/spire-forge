//! A player without a browser. It is no expert, but it plays every cook through the whole
//! house, so a change of the numbers shows up before anybody plays it.

use std::collections::VecDeque;

use carnage_core::content::cooks::CookId;
use carnage_core::content::guests::{Floor, GuestId, Rank};
use carnage_core::fight::{Act, Exit};
use carnage_core::run::{Choice, Run, Stage};

pub mod house;
pub mod power;
pub mod reference;
pub mod table;
pub mod trace;

/// A fight that takes longer than this is broken.
pub const LONGEST: u32 = 60;

/// One fight of a run.
#[derive(Clone, Debug)]
pub struct Met {
    pub guests: Vec<GuestId>,
    pub floor: Floor,
    pub rank: Rank,
    pub turns: u32,
    /// Health that the cook lost.
    pub lost: i32,
    /// How many left beaten and how many left full.
    pub beaten: usize,
    pub full: usize,
    pub won: bool,
}

/// A run from the start to the end.
#[derive(Clone, Debug)]
pub struct Report {
    pub cook: CookId,
    pub run: Run,
    pub met: Vec<Met>,
    pub won: Option<Exit>,
}

/// The player: it makes a plan for a turn and follows it.
#[derive(Default)]
pub struct Bot {
    plan: VecDeque<Act>,
}

impl Bot {
    /// The next choice.
    pub fn decide(&mut self, run: &Run) -> Choice {
        let Some(fight) = run.fight().filter(|fight| fight.outcome.is_none()) else {
            self.plan.clear();
            return house::decide(run);
        };
        if self.plan.is_empty() {
            self.plan = table::plan(fight).into();
        }
        Choice::Act(self.plan.pop_front().unwrap_or(Act::EndTurn))
    }
}

/// Plays a run to its end.
///
/// # Panics
///
/// When the bot chooses something that the run refuses, or when a fight does not end. Both
/// are mistakes in the rules or in the bot, and a test should see them.
pub fn play(cook: CookId, stars: u8, seed: u64) -> Report {
    let mut run = Run::new(cook, stars, seed);
    let mut bot = Bot::default();
    let mut met: Vec<Met> = Vec::new();
    while !run.is_over() {
        if let (Stage::Fight(brawl), Some(fight)) = (&run.stage, run.fight())
            && fight.outcome.is_some()
        {
            let left = |exit| fight.guests.iter().filter(|own| own.gone == Some(exit)).count();
            met.push(Met {
                guests: brawl.guests.clone(),
                floor: run.floor,
                rank: brawl.rank,
                turns: fight.turn,
                lost: run.health - fight.body.health,
                beaten: left(Exit::Beaten),
                full: left(Exit::Full),
                won: fight.body.health > 0,
            });
        }
        assert!(
            run.fight().is_none_or(|fight| fight.turn < LONGEST),
            "{cook:?} {seed}: this fight does not end: {:?}",
            run.stage
        );
        let choice = bot.decide(&run);
        if let Err(refusal) = run.choose(choice.clone()) {
            panic!("{cook:?} {seed}: {choice:?} was refused: {refusal:?} at {:?}", run.stage);
        }
    }
    let won = match &run.stage {
        Stage::Over(end) => end.won,
        _ => None,
    };
    Report { cook, run, met, won }
}

/// Plays many runs on all cores.
pub fn play_many(cooks: &[CookId], stars: u8, runs: u64) -> Vec<Report> {
    let jobs: Vec<(CookId, u64)> =
        (0..runs).flat_map(|seed| cooks.iter().map(move |cook| (*cook, seed))).collect();
    let cores = std::thread::available_parallelism().map_or(4, usize::from);
    let share = jobs.len().div_ceil(cores).max(1);
    std::thread::scope(|scope| {
        let threads: Vec<_> = jobs
            .chunks(share)
            .map(|jobs| {
                scope.spawn(move || {
                    jobs.iter().map(|(cook, seed)| play(*cook, stars, *seed)).collect::<Vec<_>>()
                })
            })
            .collect();
        threads.into_iter().flat_map(|thread| thread.join().expect("a bot fell over")).collect()
    })
}
