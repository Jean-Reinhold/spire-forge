//! The stove: dishes that cook from turn to turn, and the fire under them.

use crate::content::cards::{Do, Kind, NEVER, State};
use crate::content::cooks::CookId;
use crate::content::status::Status as S;
use crate::content::tools::ToolId as T;

use super::{Card, Ctx, Event, Fight, HAND, MOST_BURNERS, Pile, Refusal, Step, Who};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Burner {
    pub dish: Option<Dish>,
    /// Nothing cooks on it for so many turns.
    pub cold: u8,
}

/// A card on the stove.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dish {
    pub card: Card,
    /// Turns on the stove.
    pub age: u8,
    pub portions: u8,
}

impl Fight {
    /// Turns until a dish is done and until it burns, with everything that changes them.
    pub fn turns_of(&self, card: &Card) -> (u8, u8) {
        let (ready, burns) = card.turns().unwrap_or((1, NEVER));
        let longer = self.body.amount(S::LowFlame) as u8 + u8::from(self.has(T::Thermometer));
        (ready, burns.saturating_add(longer))
    }

    pub fn state_of(&self, dish: &Dish) -> State {
        let (ready, burns) = self.turns_of(&dish.card);
        if burns != NEVER && dish.age >= burns {
            State::Burnt
        } else if dish.age >= ready {
            State::Done
        } else {
            State::Raw
        }
    }

    /// What a dish does if it is served now.
    pub fn serves(&self, dish: &Dish) -> &'static [Do] {
        dish.card.def().dish.as_ref().map_or(&[], |cooking| cooking.does(self.state_of(dish)))
    }

    pub(super) fn has_dish(&self) -> bool {
        self.stove.iter().any(|burner| burner.dish.is_some())
    }

    pub(super) fn free_burner(&self) -> Option<usize> {
        // A warm burner is better than a cold one.
        let free = |burner: &usize| self.stove[*burner].dish.is_none();
        (0..self.stove.len()).filter(free).min_by_key(|burner| self.stove[*burner].cold)
    }

    /// Puts a dish on the best free burner.
    pub(super) fn put_on(&mut self, card: Card) {
        let Some(burner) = self.free_burner() else { return };
        let portions = card.def().dish.as_ref().map_or(1, |cooking| cooking.portions);
        self.stove[burner].dish = Some(Dish { card, age: 0, portions });
        self.dishes += 1;
        self.tally.pilot = false;
        self.tell(Event::PutOn { burner, card });
    }

    pub(super) fn serve(&mut self, burner: usize, target: Option<usize>) -> Result<(), Refusal> {
        let own = self.stove.get(burner).ok_or(Refusal::NoSuchThing)?;
        let mut dish = own.dish.ok_or(Refusal::NoSuchThing)?;
        let state = self.state_of(&dish);
        let effects = self.serves(&dish);
        let target = self.aim(effects.iter().any(Do::aims), target)?;
        let done = state == State::Done;
        let first = done && self.score.done == 0;
        self.somebody_left = false;
        self.extra = 0;
        self.score.done += i32::from(done);
        self.score.burnt += i32::from(state == State::Burnt);
        self.tally.pilot |= done && self.has(T::PilotLight);
        let ctx = Ctx { card: Some(dish.card), target, done };
        dish.card.was_used();
        dish.portions -= 1;
        let last = dish.portions == 0;
        self.stove[burner].dish = (!last).then_some(dish);
        self.tell(Event::Served { burner, state, target });
        let times = if first && self.uses(T::SilverCloche) { 2 } else { 1 };
        for _ in 0..times {
            for effect in effects {
                self.later(Step::Do(effect, ctx));
            }
        }
        if last {
            // A dish with portions keeps its spice for the last one.
            self.later(Step::Season(ctx));
        }
        if state == State::Burnt && self.uses(T::PepperMill) {
            self.give_all_later(S::Burning, 3);
        }
        if !done {
            for guest in self.present().collect::<Vec<_>>() {
                let taste = self.guests[guest].body.amount(S::FineTaste);
                self.later(Step::Give(Who::Guest(guest), S::Anger, taste));
            }
        }
        if done && self.body.has(S::HouseSpecial) {
            self.later(Step::Draw(self.body.amount(S::HouseSpecial)));
        }
        if self.cook == CookId::Olli {
            self.later(Step::Plates(1 + self.body.amount(S::LongShift)));
        }
        if last {
            let back = done && !self.bagged && self.uses(T::DoggyBag);
            self.bagged |= back;
            self.later(Step::Clear(dish.card, back));
        }
        Ok(())
    }

    /// Somebody takes a dish from the stove. The card is not lost.
    pub(super) fn take_off(&mut self, burner: usize, by: usize) {
        if let Some(dish) = self.stove[burner].dish.take() {
            self.tell(Event::Taken { burner, by });
            self.put(dish.card, None, Pile::Discard);
        }
    }

    pub(super) fn clear_raw(&mut self, by: usize) {
        for burner in 0..self.stove.len() {
            let dish = self.stove[burner].dish;
            if dish.is_some_and(|dish| self.state_of(&dish) == State::Raw) {
                self.take_off(burner, by);
            }
        }
    }

    /// The first warm burners go cold.
    pub(super) fn chill(&mut self, burners: i32, turns: u8) {
        let warm: Vec<usize> =
            (0..self.stove.len()).filter(|burner| self.stove[*burner].cold == 0).collect();
        for burner in warm.into_iter().take(burners as usize) {
            self.stove[burner].cold = turns;
            self.tell(Event::BurnerCold(burner));
        }
    }

    /// A dish that was served to the last portion leaves the stove.
    pub(super) fn clear(&mut self, card: Card, back: bool) {
        let to = if card.def().used_up {
            Pile::Gone
        } else if back && self.hand.len() < HAND {
            Pile::Hand
        } else {
            Pile::Discard
        };
        self.put(card, None, to);
    }

    /// Everything on the stove cooks. A cold burner needs its turn to get warm again.
    pub(super) fn cook_all(&mut self, turns: u8) {
        for burner in 0..self.stove.len() {
            let own = &mut self.stove[burner];
            if own.cold > 0 {
                own.cold -= 1;
                continue;
            }
            let Some(mut dish) = own.dish else { continue };
            let before = self.state_of(&dish);
            dish.age = dish.age.saturating_add(turns);
            self.now_cooked(burner, dish, before);
        }
    }

    /// Raw dishes are done at once.
    pub(super) fn finish_all(&mut self) {
        for burner in 0..self.stove.len() {
            let Some(mut dish) = self.stove[burner].dish else { continue };
            let ready = self.turns_of(&dish.card).0;
            if dish.age < ready {
                dish.age = ready;
                self.now_cooked(burner, dish, State::Raw);
            }
        }
    }

    fn now_cooked(&mut self, burner: usize, dish: Dish, before: State) {
        self.stove[burner].dish = Some(dish);
        let state = self.state_of(&dish);
        if state == before {
            return;
        }
        self.tell(Event::Cooked(burner, state));
        if state == State::Burnt && self.uses(T::FireBlanket) {
            self.later(Step::Block(Who::Cook, 7));
        }
    }

    pub(super) fn more_burners(&mut self, count: i32) {
        for _ in 0..count {
            if self.stove.len() < MOST_BURNERS {
                self.stove.push(Burner::default());
                self.tell(Event::NewBurner);
            }
        }
    }

    // The fire

    /// How often the cook can stoke the fire in one turn.
    pub fn stokes_per_turn(&self) -> i32 {
        if self.has(T::BigStove) {
            0
        } else if self.has(T::Bellows) {
            2
        } else {
            1
        }
    }

    pub fn can_stoke(&self) -> Result<(), Refusal> {
        match self.stokes_per_turn() {
            0 => Err(Refusal::NoFire),
            most if self.tally.stokes >= most => Err(Refusal::FireIsFull),
            _ => Ok(()),
        }
    }

    /// A card goes into the fire and gives 1 Heat. Messes are gone for good.
    pub(super) fn stoke(&mut self, place: usize) -> Result<(), Refusal> {
        if place >= self.hand.len() {
            return Err(Refusal::NoSuchThing);
        }
        self.can_stoke()?;
        let card = self.hand.remove(place);
        self.tally.stokes += 1;
        self.tell(Event::Stoked(card));
        match card.def().kind {
            Kind::Find => self.tell(Event::Left(card)),
            Kind::Mess => self.put(card, None, Pile::Gone),
            _ => self.put(card, None, Pile::Discard),
        }
        self.later(Step::Heat(1));
        if self.uses(T::FirePoker) {
            self.later(Step::Block(Who::Cook, 4));
        }
        for guest in self.present().collect::<Vec<_>>() {
            let grease = self.guests[guest].body.amount(S::HotGrease);
            self.later(Step::Give(Who::Guest(guest), S::Anger, grease));
        }
        Ok(())
    }
}
