//! Cards in motion: drawing, costs, playing, and where a card goes afterwards.

use crate::content::cards::{CardId, Do, Kind, Pile};
use crate::content::sauces::SauceId;
use crate::content::spices::{BUTTER, CHILI, Spice};
use crate::content::status::Status as S;
use crate::content::tools::ToolId as T;

use super::{Card, Ctx, Event, Fight, HAND, Refusal, Step, Who};

impl Fight {
    // Looking at a card

    /// The Heat that the card costs now. Nothing for cards that cannot be played.
    pub fn cost_of(&self, card: &Card) -> Option<i32> {
        let printed = card.printed_cost()?;
        let first_dish = self.dishes == 0 && self.has(T::RecipeBox);
        let gift = card.def().kind == Kind::Dish && (self.tally.pilot || first_dish);
        let cost = if card.free || gift { 0 } else { printed };
        Some(cost + i32::from(self.body.has(S::Tangled)))
    }

    /// What the card does when it is played now. A mushroom does what it means in this run.
    pub fn effects_of(&self, card: &Card) -> &'static [Do] {
        match card.def().does {
            [Do::Mushroom(which)] => {
                let which = usize::from(*which);
                self.mushrooms.meaning[which].does(self.mushrooms.known[which])
            }
            does => does,
        }
    }

    pub fn aims(&self, card: &Card) -> bool {
        self.effects_of(card).iter().any(Do::aims)
    }

    /// The cost of the card if it can be played now.
    pub fn can_play(&self, card: &Card) -> Result<i32, Refusal> {
        let cost = self.cost_of(card).ok_or(Refusal::CannotBePlayed)?;
        if cost > self.heat {
            return Err(Refusal::TooExpensive);
        }
        if card.def().kind == Kind::Dish && self.free_burner().is_none() {
            return Err(Refusal::NoBurner);
        }
        Ok(cost)
    }

    /// Checks the target. With only one guest at the table there is nothing to choose.
    pub(super) fn aim(&self, aims: bool, target: Option<usize>) -> Result<Option<usize>, Refusal> {
        if !aims {
            return Ok(None);
        }
        if let Some(guest) = target {
            return if self.is_here(guest) { Ok(target) } else { Err(Refusal::NoSuchThing) };
        }
        let mut present = self.present();
        match (present.next(), present.next()) {
            (Some(only), None) => Ok(Some(only)),
            _ => Err(Refusal::NeedsTarget),
        }
    }

    // Playing

    pub(super) fn play(&mut self, place: usize, target: Option<usize>) -> Result<(), Refusal> {
        let mut card = *self.hand.get(place).ok_or(Refusal::NoSuchThing)?;
        let cost = self.can_play(&card)?;
        let target = self.aim(self.aims(&card), target)?;
        let extra = self.extra_of(&card);
        let def = card.def();
        self.hand.remove(place);
        self.heat -= cost;
        card.free = false;
        if self.body.has(S::Tangled) {
            self.change(Who::Cook, S::Tangled, -1);
        }
        self.extra = extra;
        self.somebody_left = false;
        self.tally.cards += 1;
        self.tell(Event::Played { card, target });
        if def.kind == Kind::Attack {
            if self.tally.attacks == 0 {
                self.uses(T::CastIronPan);
            }
            if cost == 0 {
                self.uses(T::FridgeMagnet);
            }
            self.tally.attacks += 1;
        }

        if def.kind == Kind::Dish {
            self.put_on(card);
        } else {
            let ctx = Ctx { card: Some(card), target, done: false };
            for effect in self.effects_of(&card) {
                self.later(Step::Do(effect, ctx));
            }
            self.table = Some(card);
            self.later(Step::Season(ctx));
            self.later(Step::Settle(card));
        }
        if let [Do::Mushroom(which)] = def.does {
            self.learn(usize::from(*which));
        }
        self.card_was_played(def.kind);
        Ok(())
    }

    /// Habits, tools and guests that answer a card.
    fn card_was_played(&mut self, kind: Kind) {
        if self.body.has(S::ConveyorBelt) {
            self.later(Step::Plates(self.body.amount(S::ConveyorBelt)));
        }
        if kind == Kind::Find && self.body.has(S::Squirrel) {
            self.later(Step::SplashRandom(self.body.amount(S::Squirrel)));
        }
        if kind == Kind::Habit && self.uses(T::ChiliString) {
            self.give_all_later(S::Burning, 4);
        }
        if kind == Kind::Attack {
            for guest in self.present().collect::<Vec<_>>() {
                let snap = self.guests[guest].body.amount(S::IsSet);
                if snap > 0 {
                    self.change(Who::Guest(guest), S::IsSet, -snap);
                    self.later(Step::Splash(Who::Cook, snap));
                }
            }
        }
    }

    /// What the spice adds when a card has done its work.
    pub(super) fn season(&mut self, ctx: Ctx) {
        let Some(spice) = ctx.card.and_then(|card| card.spice) else { return };
        let (status, amount) = match spice {
            Spice::Butter => return self.get_block(Who::Cook, BUTTER),
            Spice::Cinnamon => return self.draw_cards(1),
            Spice::Chili => (S::Burning, CHILI),
            Spice::Garlic => (S::Limp, 1),
            Spice::Salt | Spice::Sugar | Spice::Yeast | Spice::Vinegar | Spice::Thyme => return,
        };
        let guest = match ctx.target {
            Some(target) => self.stand_in(target),
            None => self.random_guest(),
        };
        if let Some(guest) = guest {
            self.give(Who::Guest(guest), status, amount);
        }
    }

    /// The played card leaves the table.
    pub(super) fn settle(&mut self, mut card: Card) {
        self.table = None;
        self.extra = 0;
        card.was_used();
        match card.def().kind {
            Kind::Habit | Kind::Find => self.tell(Event::Left(card)),
            _ if card.def().used_up => self.put(card, None, Pile::Gone),
            _ => self.put(card, None, Pile::Discard),
        }
    }

    pub(super) fn pour(&mut self, place: usize, target: Option<usize>) -> Result<(), Refusal> {
        let sauce = *self.sauces.get(place).ok_or(Refusal::NoSuchThing)?;
        let sauce: SauceId = sauce.ok_or(Refusal::NoSuchThing)?;
        let target = self.aim(sauce.aims(), target)?;
        self.sauces[place] = None;
        self.extra = 0;
        self.somebody_left = false;
        self.tell(Event::SauceUsed(sauce));
        for effect in sauce.def().does {
            self.later(Step::Do(effect, Ctx { card: None, target, done: false }));
        }
        Ok(())
    }

    // Moving

    pub fn pile(&self, pile: Pile) -> &Vec<Card> {
        match pile {
            Pile::Hand => &self.hand,
            Pile::Draw => &self.draw,
            Pile::Discard => &self.discard,
            Pile::Gone => &self.gone,
        }
    }

    pub(super) fn pile_mut(&mut self, pile: Pile) -> &mut Vec<Card> {
        match pile {
            Pile::Hand => &mut self.hand,
            Pile::Draw => &mut self.draw,
            Pile::Discard => &mut self.discard,
            Pile::Gone => &mut self.gone,
        }
    }

    pub(super) fn put(&mut self, card: Card, from: Option<Pile>, to: Pile) {
        self.pile_mut(to).push(card);
        self.tell(Event::Moved { card, from, to });
    }

    pub(super) fn take(&mut self, pile: Pile, uid: u32) -> Option<Card> {
        let pile = self.pile_mut(pile);
        let place = pile.iter().position(|card| card.uid == uid)?;
        Some(pile.remove(place))
    }

    pub(super) fn draw_cards(&mut self, count: i32) {
        for _ in 0..count {
            if self.hand.len() >= HAND {
                return;
            }
            if self.draw.is_empty() {
                if self.discard.is_empty() {
                    return;
                }
                self.draw = std::mem::take(&mut self.discard);
                self.rng.shuffle(&mut self.draw);
                self.tell(Event::Shuffled);
            }
            if let Some(card) = self.draw.pop() {
                self.put(card, Some(Pile::Draw), Pile::Hand);
            }
        }
    }

    pub(super) fn new_card(&mut self, id: CardId) -> Card {
        self.next_uid += 1;
        Card::new(self.next_uid, id, None)
    }

    /// A new card. In the draw pile nobody knows where it is, and a full hand drops it.
    pub(super) fn make(&mut self, id: CardId, pile: Pile) {
        let card = self.new_card(id);
        let pile = if pile == Pile::Hand && self.hand.len() >= HAND { Pile::Discard } else { pile };
        self.put(card, None, pile);
        if pile == Pile::Draw {
            let last = self.draw.len() - 1;
            let place = self.rng.below(self.draw.len());
            self.draw.swap(last, place);
        }
    }

    /// Throws a card of the hand away. Finds are gone then.
    pub(super) fn toss(&mut self, uid: u32) {
        let Some(card) = self.take(Pile::Hand, uid) else { return };
        if card.def().kind == Kind::Find {
            self.tell(Event::Left(card));
        } else {
            self.put(card, Some(Pile::Hand), Pile::Discard);
        }
    }

    pub(super) fn get_heat(&mut self, amount: i32) {
        self.heat += amount;
        self.tell(Event::Heat(amount));
    }

    pub(super) fn get_coins(&mut self, amount: i32) {
        self.coins += amount;
        self.tell(Event::Coins(amount));
    }

    // The forest

    /// Brings finds into the hand, as long as there is room. One of four is a mushroom.
    pub(super) fn forage(&mut self, count: i32) {
        for _ in 0..count {
            if self.hand.len() >= HAND {
                return;
            }
            let some = if self.rng.percent(25) { CardId::MUSHROOMS } else { CardId::PLAIN_FINDS };
            let id = self.rng.pick(&some);
            self.make(id, Pile::Hand);
        }
    }

    /// The cook knows from now on what a mushroom does.
    pub(super) fn learn(&mut self, which: usize) {
        if !self.mushrooms.known[which] {
            self.mushrooms.known[which] = true;
            self.tell(Event::Learned(CardId::MUSHROOMS[which]));
        }
    }

    pub(super) fn learn_one(&mut self) {
        let unknown: Vec<usize> = (0..4).filter(|which| !self.mushrooms.known[*which]).collect();
        if !unknown.is_empty() {
            let which = self.rng.pick(&unknown);
            self.learn(which);
        }
    }
}
