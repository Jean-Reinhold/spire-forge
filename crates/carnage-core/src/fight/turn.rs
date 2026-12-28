//! The course of a turn, from the first card to the last guest.

use std::iter::repeat_n;

use crate::content::cards::{CardId, Layer};
use crate::content::spices::Spice;
use crate::content::status::Status as S;
use crate::content::tools::ToolId as T;

use super::plates::RINSE;
use super::{
    BURNERS, Burner, Card, Ctx, Event, Fight, HAND, HEAT, HOLD, MOST_BURNERS, Setup, Step, Tally,
    Who,
};

impl Fight {
    /// Everybody sits down, and the first turn begins.
    pub(super) fn begin(&mut self, setup: &Setup) {
        for own in setup.deck {
            self.next_uid += 1;
            self.draw.push(Card::new(self.next_uid, own.id, own.spice));
        }
        if self.has(T::OldChimney) {
            for _ in 0..2 {
                let soot = self.new_card(CardId::Soot);
                self.draw.push(soot);
            }
        }
        self.rng.shuffle(&mut self.draw);
        // Vinegar floats: these cards lie on top.
        self.draw.sort_by_key(|card| card.has(Spice::Vinegar));
        let burners =
            BURNERS + usize::from(self.has(T::Trivet)) + 2 * usize::from(self.has(T::LongTable));
        self.stove = vec![Burner::default(); burners.min(MOST_BURNERS)];
        for id in setup.guests {
            self.seat(*id);
        }
        self.later(Step::BeginTurn);
        self.run();
    }

    /// The cook draws until the hand has so many cards.
    pub fn hold(&self) -> usize {
        let hatch = usize::from(self.has(T::ServingHatch));
        let table = usize::from(self.has(T::LongTable));
        HOLD + hatch - table + self.body.amount(S::LongArms) as usize
    }

    pub fn heat_per_turn(&self) -> i32 {
        let more = [T::BigStove, T::OpenKitchen, T::GoldenFork, T::CashRegister, T::OldChimney];
        HEAT + more.into_iter().filter(|tool| self.has(*tool)).count() as i32
    }

    // The turn of the cook

    pub(super) fn begin_turn(&mut self) {
        self.turn += 1;
        self.tally = Tally::default();
        for guest in &mut self.guests {
            guest.hurt = 0;
            guest.fed = 0;
        }
        self.tell(Event::TurnBegins(self.turn));
        let foam = self.body.amount(S::Foam);
        self.body.block = self.body.block.min(foam);
        if foam > 0 {
            self.change(Who::Cook, S::Foam, foam / 2 - foam);
        }
        self.ends(S::CakeStand);
        if self.turn > 1 {
            self.cook_all(1);
        }
        if self.turn == 3 && self.uses(T::EggTimer) {
            self.finish_all();
        }
        let chilled = self.ends(S::Chilled);
        let matches = i32::from(self.turn == 1 && self.uses(T::Matchbox));
        self.heat = 0;
        self.get_heat((self.heat_per_turn() + matches - chilled).max(0));
        self.later(Step::DrawUp);
        self.later(Step::Habits);
    }

    /// Everything of this status goes away from the cook. Says how much it was.
    pub(super) fn ends(&mut self, status: S) -> i32 {
        let amount = self.body.amount(status);
        if amount > 0 {
            self.change(Who::Cook, status, -amount);
        }
        amount
    }

    pub(super) fn draw_up(&mut self) {
        let mut missing = self.hold().saturating_sub(self.hand.len()).max(1);
        if self.turn == 1 {
            missing += if self.uses(T::CorkBoard) { 2 } else { 0 };
            let floating = self.draw.iter().filter(|card| card.has(Spice::Vinegar)).count();
            missing = missing.max(floating).min(HAND);
        }
        self.draw_cards(missing as i32);
    }

    /// What happens at the start of a turn, once the hand is there.
    pub(super) fn habits(&mut self) {
        self.players_turn = true;
        if self.turn == 1 {
            self.tools_at_start();
        }
        let hone = self.body.amount(S::MorningHone);
        let eyes = self.body.amount(S::SharpEyes);
        let dough = self.body.amount(S::Proofing);
        self.later(Step::Give(Who::Cook, S::Edge, hone));
        self.later(Step::Forage(eyes));
        self.queue.extend(repeat_n(Step::Layer(Layer::Sponge), dough as usize));
    }

    /// Tools that work once, at the start of a fight.
    fn tools_at_start(&mut self) {
        for (tool, status, amount) in
            [(T::LeatherBelt, S::Edge, 2), (T::RubberDuck, S::Foam, 8), (T::WoolSocks, S::Warm, 3)]
        {
            if self.uses(tool) {
                self.later(Step::Give(Who::Cook, status, amount));
            }
        }
        if self.uses(T::TeaTowel) {
            self.later(Step::Block(Who::Cook, 7));
        }
        if self.uses(T::Rucksack) {
            self.later(Step::Forage(1));
        }
        if self.uses(T::CakeBoard) {
            self.later(Step::Layer(Layer::Sponge));
        }
        for (tool, status, amount) in [
            (T::SaltShaker, S::Salted, 2),
            (T::OpenKitchen, S::Anger, 1),
            (T::ServingHatch, S::Anger, 2),
        ] {
            if self.uses(tool) {
                self.give_all_later(status, amount);
            }
        }
    }

    pub(super) fn give_all_later(&mut self, status: S, amount: i32) {
        for guest in self.present().collect::<Vec<_>>() {
            self.later(Step::Give(Who::Guest(guest), status, amount));
        }
    }

    pub(super) fn end_turn(&mut self) {
        self.players_turn = false;
        self.tell(Event::TurnEnds);
        if self.hand.len() >= 3 && self.uses(T::StepStool) {
            self.later(Step::Block(Who::Cook, 6));
        }
        for card in self.hand.clone() {
            for effect in card.def().nags {
                self.later(Step::Do(effect, Ctx { card: Some(card), ..Ctx::default() }));
            }
        }
        let dishes = self.stove.iter().filter(|burner| burner.dish.is_some()).count() as i32;
        self.later(Step::Block(Who::Cook, dishes * self.body.amount(S::SlowCooker)));
        let clean = self.take_plates(self.body.amount(S::RinseCycle));
        self.later(Step::Block(Who::Cook, clean * RINSE));
        self.later(Step::Block(Who::Cook, self.body.amount(S::Crust)));
        self.later(Step::CookEnds);
    }

    /// The cook warms up and burns, and then the guests act from left to right.
    pub(super) fn cook_ends(&mut self) {
        self.felt.clear();
        self.warms(Who::Cook);
        self.burns(Who::Cook);
        for guest in 0..self.guests.len() {
            self.later(Step::GuestActs(guest));
        }
        self.later(Step::RoundEnds);
    }

    /// Heals at the end of a turn. Then there is 1 less.
    pub(super) fn warms(&mut self, who: Who) {
        let warm = self.body_of(who).amount(S::Warm);
        if warm > 0 {
            self.heal(who, warm);
            self.change(who, S::Warm, -1);
        }
    }
}
