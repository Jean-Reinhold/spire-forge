//! Damage, food, Block and health.

use crate::content::cards::Kind;
use crate::content::status::Status as S;
use crate::content::tools::ToolId as T;

use super::{Aim, Card, Event, Exit, Fight, Harm, SALT, Step, Who};

/// So much damage or so much food in one turn lets the pressure out of somebody who ferments.
const RELIEF: (i32, i32) = (15, 8);
/// Health after the Candle Stub.
const STUB: i32 = 25;

impl Fight {
    // The cook hits

    /// More damage for the first hit of an attack, from tools.
    pub fn extra_of(&self, card: &Card) -> i32 {
        if card.def().kind != Kind::Attack {
            return 0;
        }
        let pan = if self.tally.attacks == 0 && self.has(T::CastIronPan) { 5 } else { 0 };
        let magnet = if self.cost_of(card) == Some(0) && self.has(T::FridgeMagnet) { 3 } else { 0 };
        pan + magnet
    }

    /// The damage of the next hit of the cook, no matter whom it reaches.
    pub fn hit_now(&self, base: i32, edges: i32) -> i32 {
        let damage = base + edges * self.body.amount(S::Edge) + self.body.amount(S::Anger);
        if self.body.has(S::Limp) { damage / 2 } else { damage }
    }

    /// The damage of one hit of the cook on a guest right now, before Block. `edges` says how
    /// often Edge counts.
    pub fn hit_on(&self, base: i32, edges: i32, guest: usize) -> i32 {
        let body = &self.guests[guest].body;
        if body.has(S::ShutTight) {
            return 0;
        }
        let mut damage = base
            + self.extra
            + edges * self.body.amount(S::Edge)
            + self.body.amount(S::Anger)
            + if body.has(S::Salted) { SALT } else { 0 };
        if self.body.has(S::Limp) {
            damage /= 2;
        }
        if damage < body.amount(S::Shell) {
            damage = damage.min(1);
        }
        damage.max(0)
    }

    fn find(&mut self, aim: Aim) -> Option<usize> {
        match aim {
            Aim::Near(guest) => self.stand_in(guest),
            Aim::Only(guest) => self.is_here(guest).then_some(guest),
            Aim::Random => self.random_guest(),
        }
    }

    /// One hit of the cook.
    pub(super) fn strike(&mut self, aim: Aim, base: i32, edges: i32) {
        let Some(guest) = self.find(aim) else { return };
        let who = Who::Guest(guest);
        let damage = self.hit_on(base, edges, guest);
        self.extra = 0;
        self.tally.hits += 1;
        if self.body.has(S::Edge) && self.tally.hits > self.body.amount(S::GoodKnife) {
            self.change(Who::Cook, S::Edge, -1);
        }
        self.wear(Who::Cook, who);
        if self.lid_holds(who) {
            return;
        }
        let blocked = self.take_block(who, damage);
        let mut through = damage - blocked;
        let wobbles = self.guests[guest].body.amount(S::Wobbles);
        if wobbles > 0 {
            through = through.min(wobbles);
        }
        self.guest_loses(guest, Harm::Hit, through, blocked);
        if self.is_here(guest) {
            self.guest_was_hit(guest, damage, through);
        }
    }

    /// Peculiarities that answer a hit.
    fn guest_was_hit(&mut self, guest: usize, damage: i32, through: i32) {
        let who = Who::Guest(guest);
        let body = &self.guests[guest].body;
        let light = body.amount(S::LightAsAir);
        let half = body.health / 2;
        if through > 0 && body.has(S::Candles) {
            self.change(who, S::Candles, -1);
        }
        if damage >= 10 && self.guests[guest].body.has(S::Collects) {
            self.change(who, S::Collects, -1);
        }
        if light > 0 && damage >= light {
            self.change(who, S::LightAsAir, -light);
            self.lose_health(who, half);
        }
    }

    // The cook feeds

    /// Food for a guest. Food without an aim finds somebody who eats.
    pub(super) fn feed(&mut self, aim: Aim, food: i32, done: bool) {
        let aim = match aim {
            Aim::Random => {
                let eaters: Vec<usize> =
                    self.present().filter(|guest| self.guests[*guest].appetite > 0).collect();
                if eaters.is_empty() { aim } else { Aim::Only(self.rng.pick(&eaters)) }
            }
            aim => aim,
        };
        let Some(guest) = self.find(aim) else { return };
        let who = Who::Guest(guest);
        let mut food = food + i32::from(self.has(T::BigLadle));
        let own = &self.guests[guest];
        if own.body.has(S::ShutTight) {
            self.tell(Event::NoEffect(who));
            return;
        }
        if own.appetite == 0 {
            // Who does not eat gets it in the face.
            self.splash(who, (food + 1) / 2);
            return;
        }
        if done && own.body.has(S::FineTaste) {
            food *= 2;
        }
        if own.is_humble() {
            food *= 2;
        }
        let tooth = self.body.amount(S::SweetTooth);
        if tooth > 0 {
            self.first([Step::Block(Who::Cook, tooth)]);
        }
        self.eats(guest, food);
    }

    /// A guest eats, wherever the food comes from.
    pub(super) fn eats(&mut self, guest: usize, food: i32) {
        let own = &mut self.guests[guest];
        if own.appetite == 0 {
            return;
        }
        let eaten = food.clamp(0, own.hunger);
        own.hunger -= eaten;
        own.fed += eaten;
        let full = own.hunger == 0;
        self.tell(Event::Fed(guest, eaten));
        self.relief(guest);
        if full {
            self.leaves(guest, Exit::Full);
        }
    }

    // Guests hit

    /// One hit of a guest on the cook.
    pub(super) fn bite(&mut self, guest: usize, base: i32) {
        if !self.is_here(guest) {
            return;
        }
        let who = Who::Guest(guest);
        let body = &self.guests[guest].body;
        let mut damage = self.harder(base) + body.amount(S::Anger);
        if self.has_dish() {
            damage += body.amount(S::ManyEyes);
        }
        if self.body.has(S::Salted) {
            damage += SALT;
        }
        if body.has(S::Limp) {
            damage /= 2;
        }
        self.wear(who, Who::Cook);
        if self.lid_holds(Who::Cook) {
            self.felt.push((guest, 0));
            return;
        }
        self.felt.push((guest, damage));
        let blocked = self.take_block(Who::Cook, damage);
        let mut through = damage - blocked;
        if through > 0 {
            if self.bites == 0 && self.uses(T::OvenGlove) {
                through = (through - 6).max(0);
            }
            self.bites += 1;
        }
        let lost = self.cook_loses(Harm::Hit, through, blocked);
        let answer = self.body.amount(S::CounterService);
        let nettles = self.body.amount(S::NettleHedge);
        self.first([Step::Splash(who, answer), Step::Give(who, S::Burning, nettles)]);
        if lost > 0 {
            self.layer_falls();
            // It was a bite, so the guest is less hungry now.
            self.eats(guest, lost);
        }
    }

    // Both

    /// What every hit uses up: Limp of the one who hits, and Salted of the one who is hit.
    fn wear(&mut self, by: Who, to: Who) {
        for (who, status) in [(by, S::Limp), (to, S::Salted)] {
            if self.body_of(who).has(status) {
                self.change(who, status, -1);
            }
        }
    }

    fn lid_holds(&mut self, who: Who) -> bool {
        let holds = self.body_of(who).has(S::Lid);
        if holds {
            self.change(who, S::Lid, -1);
            self.tell(Event::NoEffect(who));
        }
        holds
    }

    /// Damage that is not a hit. Block stops it.
    pub(super) fn splash(&mut self, to: Who, amount: i32) {
        if amount <= 0 {
            return;
        }
        match to {
            Who::Cook => {
                let blocked = self.take_block(to, amount);
                self.cook_loses(Harm::Splash, amount - blocked, blocked);
            }
            Who::Guest(guest) if self.is_here(guest) => {
                if self.guests[guest].body.has(S::ShutTight) {
                    self.tell(Event::NoEffect(to));
                    return;
                }
                let blocked = self.take_block(to, amount);
                self.guest_loses(guest, Harm::Splash, amount - blocked, blocked);
            }
            Who::Guest(_) => {}
        }
    }

    /// Health that goes away directly.
    pub(super) fn lose_health(&mut self, who: Who, amount: i32) {
        match who {
            Who::Cook => {
                self.cook_loses(Harm::Loss, amount, 0);
            }
            Who::Guest(guest) if self.is_here(guest) => {
                self.guest_loses(guest, Harm::Loss, amount, 0);
            }
            Who::Guest(_) => {}
        }
    }

    /// The fire at the end of a turn.
    pub(super) fn burns(&mut self, who: Who) {
        let fire = self.body_of(who).amount(S::Burning);
        if fire > 0 {
            self.change(who, S::Burning, fire / 2 - fire);
            self.lose_health(who, fire);
        }
    }

    /// Takes damage out of the Block, and says how much it stopped.
    fn take_block(&mut self, who: Who, damage: i32) -> i32 {
        let body = self.body_mut(who);
        let blocked = body.block.min(damage).max(0);
        body.block -= blocked;
        if blocked > 0 && body.block == 0 {
            let tears = body.amount(S::Tears);
            self.tell(Event::BlockBroke(who));
            if tears > 0 {
                self.first([Step::Give(Who::Cook, S::Limp, tears)]);
            }
        }
        blocked
    }

    fn guest_loses(&mut self, guest: usize, harm: Harm, through: i32, blocked: i32) {
        let own = &mut self.guests[guest];
        let lost = through.clamp(0, own.body.health);
        own.body.health -= lost;
        own.hurt += lost;
        let beaten = own.body.health == 0;
        self.tell(Event::Struck { to: Who::Guest(guest), harm, lost, blocked });
        self.relief(guest);
        if beaten {
            self.leaves(guest, Exit::Beaten);
        }
    }

    /// Enough of anything in one turn lets the pressure out.
    fn relief(&mut self, guest: usize) {
        let own = &self.guests[guest];
        let anger = own.body.amount(S::Anger);
        let enough = own.hurt >= RELIEF.0 || own.fed >= RELIEF.1;
        if enough && anger > 0 && own.body.has(S::Ferments) {
            self.change(Who::Guest(guest), S::Anger, -anger);
        }
    }

    fn cook_loses(&mut self, harm: Harm, through: i32, blocked: i32) -> i32 {
        let lost = through.clamp(0, self.body.health);
        self.body.health -= lost;
        self.score.lost += lost;
        self.tell(Event::Struck { to: Who::Cook, harm, lost, blocked });
        if self.body.health == 0 && self.candle && self.uses(T::CandleStub) {
            self.candle = false;
            self.tell(Event::CookRises);
            self.heal(Who::Cook, STUB);
        }
        lost
    }

    pub(super) fn heal(&mut self, who: Who, amount: i32) {
        if matches!(who, Who::Guest(guest) if !self.is_here(guest)) {
            return;
        }
        let body = self.body_mut(who);
        let healed = amount.min(body.max - body.health).max(0);
        body.health += healed;
        if healed > 0 {
            self.tell(Event::Healed(who, healed));
        }
    }

    pub(super) fn get_block(&mut self, who: Who, amount: i32) {
        if amount <= 0 || matches!(who, Who::Guest(guest) if !self.is_here(guest)) {
            return;
        }
        self.body_mut(who).block += amount;
        self.tell(Event::GotBlock(who, amount));
    }

    /// Somebody gets a status.
    pub(super) fn give(&mut self, who: Who, status: S, amount: i32) {
        if amount <= 0 || matches!(who, Who::Guest(guest) if !self.is_here(guest)) {
            return;
        }
        let years = if status == S::Edge { self.body_of(who).amount(S::FortyYears) } else { 0 };
        self.change(who, status, amount + years);
    }

    /// Changes a number without any rule in between.
    pub(super) fn change(&mut self, who: Who, status: S, by: i32) {
        self.body_mut(who).add(status, by);
        self.tell(Event::Status(who, status, by));
    }
}
