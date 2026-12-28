//! Guests at the table: how they sit down, choose, act and leave.

use std::iter::repeat_n;

use serde::{Deserialize, Serialize};

use crate::content::cards::Pile;
use crate::content::guests::{Deed, GuestId, Mind, Move, Rank};
use crate::content::status::Status as S;
use crate::content::tools::ToolId as T;

use super::{Body, Event, Fight, PATIENCE, Step, TIP, Who};

/// So many guests fit at the table.
pub const SEATS: usize = 4;
/// What a stolen dish is worth to the thief.
const STOLEN: i32 = 8;
/// What one burnt card is worth to the Hearth.
const FUEL: i32 = 2;
/// Damage of an egg that breaks.
const EGG: i32 = 18;

/// How a guest left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Exit {
    Beaten,
    Full,
    /// It was an egg.
    Broken,
}

#[derive(Clone, Debug)]
pub struct Guest {
    pub id: GuestId,
    pub body: Body,
    /// How much it can eat. Nothing for guests that do not eat.
    pub appetite: i32,
    /// What is left of it.
    pub hunger: i32,
    /// The moves on its two signs: places in its list.
    pub now: usize,
    pub then: usize,
    /// How far its mind is.
    step: usize,
    /// Health that it lost and food that it ate since the last turn began.
    pub hurt: i32,
    pub fed: i32,
    pub gone: Option<Exit>,
}

impl Guest {
    pub fn plan(&self) -> &'static Move {
        &self.id.def().moves[self.now]
    }

    /// With half of its health or less, a guest that eats is humble, and food counts double.
    pub fn is_humble(&self) -> bool {
        self.appetite > 0 && self.body.health * 2 <= self.body.max
    }

    pub fn next_plan(&self) -> &'static Move {
        &self.id.def().moves[self.then]
    }
}

impl Fight {
    /// A guest sits down, and its first two moves are on its signs.
    pub(super) fn seat(&mut self, id: GuestId) {
        let def = id.def();
        // With one star or more, everybody has an eighth more health.
        let stars = self.stars;
        let more = |value: i32| if stars >= 1 { value + value / 8 } else { value };
        let health = more(self.guest_rng.between(def.health.0, def.health.1));
        let appetite = more(def.hunger);
        let mut body = Body::new(health, health);
        body.block = def.block;
        for (status, amount) in def.traits {
            body.add(*status, *amount);
        }
        if self.stars >= 4 && def.rank != Rank::Normal {
            body.add(S::Anger, 1);
        }
        // Two of a kind do not move in step.
        let step = self.guests.iter().filter(|other| other.id == id).count();
        self.guests.push(Guest {
            id,
            body,
            appetite,
            hunger: appetite,
            now: usize::MAX,
            then: usize::MAX,
            step,
            hurt: 0,
            fed: 0,
            gone: None,
        });
        self.plan_anew(self.guests.len() - 1);
    }

    fn plan_anew(&mut self, guest: usize) {
        self.advance(guest);
        self.advance(guest);
    }

    /// The second sign moves up, and a new one appears behind it.
    pub(super) fn advance(&mut self, guest: usize) {
        let new = self.choose(guest);
        let own = &mut self.guests[guest];
        own.now = own.then;
        own.then = new;
    }

    fn choose(&mut self, guest: usize) -> usize {
        let own = &mut self.guests[guest];
        let step = own.step;
        own.step += 1;
        let from = |list: &[u8]| usize::from(list[step % list.len()]);
        match own.id.def().mind {
            Mind::Cycle(moves) => from(moves),
            Mind::Tiers(tiers) => {
                let left = own.body.amount(S::Tiers) as usize;
                from(tiers[tiers.len() - left])
            }
            Mind::Mixed(moves) => {
                let last = own.then;
                let others: Vec<(usize, u32)> = moves
                    .iter()
                    .map(|(place, weight)| (usize::from(*place), *weight))
                    .filter(|(place, _)| *place != last)
                    .collect();
                self.guest_rng.weighted(&others)
            }
        }
    }

    // The turn of a guest

    /// How often a guest moves in this turn.
    pub fn moves_of(&self, guest: usize) -> usize {
        let body = &self.guests[guest].body;
        if body.has(S::Stuck) {
            0
        } else if body.has(S::DoubleShot) && self.turn.is_multiple_of(2) {
            2
        } else {
            1
        }
    }

    pub(super) fn guest_acts(&mut self, guest: usize) {
        if !self.is_here(guest) {
            return;
        }
        let moves = self.moves_of(guest);
        let body = &mut self.guests[guest].body;
        if !body.has(S::Firm) {
            body.block = 0;
        }
        if body.has(S::Stuck) {
            self.change(Who::Guest(guest), S::Stuck, -1);
        }
        self.first([Step::GuestEnds(guest)]);
        self.first(repeat_n(Step::GuestMoves(guest), moves));
    }

    pub(super) fn guest_moves(&mut self, guest: usize) {
        if !self.is_here(guest) {
            return;
        }
        self.tell(Event::GuestActs(guest));
        let deeds = self.guests[guest].plan().does;
        self.first([Step::Advance(guest)]);
        self.first(deeds.iter().map(|deed| Step::Deed(guest, deed)));
    }

    /// With two stars or more, everybody hits a little harder.
    pub(super) fn harder(&self, damage: i32) -> i32 {
        if self.stars >= 2 { damage + (damage + 5) / 10 } else { damage }
    }

    pub(super) fn deed(&mut self, guest: usize, deed: &'static Deed) {
        if !self.is_here(guest) {
            return;
        }
        let who = Who::Guest(guest);
        let everybody: Vec<Who> = self.present().map(Who::Guest).collect();
        match *deed {
            Deed::Hit(damage, times) => {
                self.first(repeat_n(Step::Bite(guest, damage), times as usize));
            }
            Deed::HitPer(damage, status) => {
                let times = self.guests[guest].body.amount(status);
                self.first(repeat_n(Step::Bite(guest, damage), times as usize));
            }
            Deed::Block(amount) => self.get_block(who, amount),
            Deed::BlockAll(amount) => {
                self.first(everybody.into_iter().map(|who| Step::Block(who, amount)));
            }
            Deed::HealAll(amount) => {
                self.first(everybody.into_iter().map(|who| Step::Heal(who, amount)));
            }
            Deed::Gain(status, amount) => self.give(who, status, amount),
            Deed::GainAll(status, amount) => {
                self.first(everybody.into_iter().map(|who| Step::Give(who, status, amount)));
            }
            Deed::Lose(status) => {
                let amount = self.guests[guest].body.amount(status);
                if amount > 0 {
                    self.change(who, status, -amount);
                }
            }
            Deed::Give(status, amount) => self.give(Who::Cook, status, amount),
            Deed::Mess(card, count, pile) => {
                self.first(repeat_n(Step::Make(card, pile), count as usize));
            }
            Deed::Steal => self.steal(guest),
            Deed::ClearRaw => self.clear_raw(guest),
            Deed::Chill(burners, turns) => self.chill(burners, turns),
            Deed::Pull(count) => {
                self.burn_top(count);
            }
            Deed::Bring(some) => {
                if everybody.len() < SEATS {
                    let id = self.guest_rng.pick(some);
                    self.seat(id);
                    self.tell(Event::GuestComes(self.guests.len() - 1));
                }
            }
        }
    }

    /// Cards from the top of the draw pile are used up. Says how many there were.
    fn burn_top(&mut self, count: i32) -> i32 {
        let mut burnt = 0;
        for _ in 0..count {
            let Some(card) = self.draw.pop() else { break };
            self.put(card, Some(Pile::Draw), Pile::Gone);
            burnt += 1;
        }
        burnt
    }

    /// Takes the first dish from the stove and eats it.
    fn steal(&mut self, guest: usize) {
        if let Some(burner) = self.stove.iter().position(|burner| burner.dish.is_some()) {
            self.take_off(burner, guest);
            self.eats(guest, STOLEN);
        }
    }

    pub(super) fn guest_ends(&mut self, guest: usize) {
        if !self.is_here(guest) {
            return;
        }
        let who = Who::Guest(guest);
        let body = &mut self.guests[guest].body;
        let rises = body.amount(S::Rises);
        body.max += rises;
        let [crust, ferments, devours, nervous] =
            [S::Crust, S::Ferments, S::Devours, S::Nervous].map(|status| body.amount(status));
        self.heal(who, rises);
        self.warms(who);
        self.get_block(who, crust);
        self.give(who, S::Anger, ferments + i32::from(self.turn >= PATIENCE));
        let fuel = self.burn_top(devours) * FUEL;
        if fuel > 0 {
            self.eats(guest, fuel);
        }
        self.burns(who);
        if nervous > 0 && self.is_here(guest) {
            self.change(who, S::Nervous, -1);
            if nervous == 1 {
                self.leaves(guest, Exit::Broken);
                self.splash(Who::Cook, EGG);
            }
        }
    }

    // Leaving

    pub(super) fn leaves(&mut self, guest: usize, exit: Exit) {
        if !self.is_here(guest) || (exit == Exit::Beaten && self.tier_falls(guest)) {
            return;
        }
        self.guests[guest].gone = Some(exit);
        self.somebody_left = true;
        self.tell(Event::GuestLeaves(guest, exit));
        if exit == Exit::Full {
            if !self.has(T::CashRegister) {
                self.get_coins(TIP);
            }
            if self.uses(T::BreadBasket) {
                self.later(Step::Heal(Who::Cook, 3));
            }
        }
        if self.uses(T::DinnerBell) {
            self.later(Step::Heat(1));
            self.later(Step::Draw(1));
        }
        for other in self.present().collect::<Vec<_>>() {
            let twins = self.guests[other].body.amount(S::Twins);
            self.give(Who::Guest(other), S::Anger, twins);
        }
    }

    /// A cake with tiers does not leave before the last one has fallen.
    fn tier_falls(&mut self, guest: usize) -> bool {
        let who = Who::Guest(guest);
        let own = &mut self.guests[guest];
        if own.body.amount(S::Tiers) <= 1 {
            return false;
        }
        own.body.health = own.body.max;
        own.body.block = 0;
        own.step = 0;
        self.change(who, S::Tiers, -1);
        self.tell(Event::TierFalls(guest));
        self.plan_anew(guest);
        true
    }
}
