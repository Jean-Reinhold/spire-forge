//! The two signs over the head of a guest.
//!
//! The first sign shows what really arrives. The fight does not guess it: it plays the turn
//! of the guests on a copy of the table and looks at the hits. The second sign counts with
//! what is known now, because the player acts before it comes true.

use crate::content::guests::{Deed, Move};
use crate::content::status::Status as S;

use super::{Fight, SALT, Step};

/// More health than a table of guests can take in one turn.
const PLENTY: i32 = 1_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sign {
    pub name: &'static str,
    /// The damage of every hit before Block, one after the other.
    pub hits: Vec<i32>,
    pub does: &'static [Deed],
}

impl Sign {
    fn new(plan: &'static Move, hits: Vec<i32>) -> Self {
        Self { name: plan.name, hits, does: plan.does }
    }

    pub fn damage(&self) -> i32 {
        self.hits.iter().sum()
    }
}

/// What a guest shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signs {
    /// Nothing when the guest is Stuck.
    pub now: Option<Sign>,
    /// Nothing when nobody can see it.
    pub then: Option<Sign>,
    /// Both moves come in this turn.
    pub both: bool,
}

impl Fight {
    /// The signs of all guests, with nothing for those who left.
    pub fn signs(&self) -> Vec<Signs> {
        let felt = self.rehearse().felt;
        (0..self.guests.len())
            .map(
                |guest| {
                    if self.is_here(guest) { self.signs_of(guest, &felt) } else { Signs::default() }
                },
            )
            .collect()
    }

    /// The damage before Block that arrives if the turn ends now.
    pub fn incoming(&self) -> i32 {
        self.rehearse().felt.iter().map(|(_, damage)| damage).sum()
    }

    /// The health that the cook gets or loses if the turn ends now.
    pub fn outlook(&self) -> i32 {
        self.rehearse().body.health - PLENTY - self.body.health
    }

    /// Plays the turn of the guests on a copy, where the cook cannot fall.
    fn rehearse(&self) -> Self {
        let mut copy = self.clone();
        copy.watched = false;
        copy.rehearsal = true;
        copy.ask = None;
        copy.queue.clear();
        copy.body.max += PLENTY;
        copy.body.health += PLENTY;
        copy.later(Step::EndTurn);
        copy.run();
        copy
    }

    fn signs_of(&self, guest: usize, felt: &[(usize, i32)]) -> Signs {
        let own = &self.guests[guest];
        let mut hits: Vec<i32> =
            felt.iter().filter(|(by, _)| *by == guest).map(|(_, damage)| *damage).collect();
        let hidden = own.body.has(S::Steam);
        match self.moves_of(guest) {
            0 => Signs {
                now: None,
                then: (!hidden).then(|| Sign::new(own.plan(), self.guess(guest, own.plan(), &[]))),
                both: false,
            },
            1 => Signs {
                now: Some(Sign::new(own.plan(), hits)),
                then: (!hidden).then(|| {
                    Sign::new(own.next_plan(), self.guess(guest, own.next_plan(), own.plan().does))
                }),
                both: false,
            },
            _ => {
                let first = self.guess(guest, own.plan(), &[]).len().min(hits.len());
                let second = hits.split_off(first);
                Signs {
                    now: Some(Sign::new(own.plan(), hits)),
                    then: Some(Sign::new(own.next_plan(), second)),
                    both: true,
                }
            }
        }
    }

    /// The hits of a move that comes after some deeds, if nothing else changes.
    fn guess(&self, guest: usize, plan: &'static Move, before: &[Deed]) -> Vec<i32> {
        let body = &self.guests[guest].body;
        let gained = |status: S| -> i32 {
            before
                .iter()
                .map(|deed| match deed {
                    Deed::Gain(own, amount) | Deed::GainAll(own, amount) if *own == status => {
                        *amount
                    }
                    Deed::Lose(own) if *own == status => -body.amount(status),
                    _ => 0,
                })
                .sum()
        };
        let salted = before.iter().any(|deed| matches!(deed, Deed::Give(S::Salted, _)));
        let eyes = if self.has_dish() { body.amount(S::ManyEyes) } else { 0 };
        let anger = body.amount(S::Anger) + gained(S::Anger) + eyes;
        let hits = plan.does.iter().flat_map(|deed| {
            let (damage, times) = match deed {
                Deed::Hit(damage, times) => (*damage, *times),
                Deed::HitPer(damage, status) => (*damage, body.amount(*status) + gained(*status)),
                _ => (0, 0),
            };
            let damage = self.harder(damage) + anger + if salted { SALT } else { 0 };
            std::iter::repeat_n(damage, times.max(0) as usize)
        });
        hits.collect()
    }
}
