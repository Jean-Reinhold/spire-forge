//! What every effect of a card does.

use std::iter::repeat_n;

use crate::content::cards::{Cond, Count, Do, Kind, Layer, N, To};
use crate::content::status::Status as S;

use super::{Aim, Card, Ctx, Event, Fight, HAND, Step, Who, Why};

impl Fight {
    // Numbers

    pub fn count_of(&self, what: Count) -> i32 {
        match what {
            Count::Edge => self.body.amount(S::Edge),
            Count::Hand => self.hand.len() as i32,
            Count::Finds => {
                self.hand.iter().filter(|card| card.def().kind == Kind::Find).count() as i32
            }
            Count::Layers => self.cake.len() as i32,
            Count::Plates => self.plates,
        }
    }

    pub fn number(&self, n: N) -> i32 {
        match n {
            N::Is(value) => value,
            N::Per(each, what) => each * self.count_of(what),
            N::Plus(base, each, what) => base + each * self.count_of(what),
        }
    }

    /// One printed damage, food or Block number with the spice of its card.
    pub fn size(&self, card: Option<&Card>, value: i32) -> i32 {
        let Some(card) = card else { return value };
        let forest = if card.def().kind == Kind::Find { self.body.amount(S::OldForest) } else { 0 };
        card.sizes(value) + forest
    }

    /// A damage, food or Block number as a whole. The spice changes the first number on the
    /// card, so the text of the card can say the same.
    pub fn sized(&self, card: Option<&Card>, n: N) -> i32 {
        match n {
            N::Is(value) => self.size(card, value),
            N::Per(each, what) => self.size(card, each) * self.count_of(what),
            N::Plus(base, each, what) => self.size(card, base) + each * self.count_of(what),
        }
    }

    pub fn holds(&self, cond: Cond) -> bool {
        match cond {
            Cond::HasEdge(least) => self.body.amount(S::Edge) >= least,
            Cond::HasPlates(least) => self.plates >= least,
            Cond::SomebodyLeft => self.somebody_left,
        }
    }

    // Whom it reaches

    fn hits(&mut self, to: To, base: i32, times: i32, edges: i32, ctx: Ctx) {
        let times = times.max(0) as usize;
        for aim in self.aims_at(to, ctx) {
            self.first(repeat_n(Step::Strike(aim, base, edges), times));
        }
    }

    fn feeds(&mut self, to: To, food: i32, times: i32, ctx: Ctx) {
        let times = times.max(0) as usize;
        for aim in self.aims_at(to, ctx) {
            self.first(repeat_n(Step::Feed(aim, food, ctx.done), times));
        }
    }

    /// Everybody whom an effect reaches, from the right to the left, because every step goes
    /// to the front of the queue.
    fn aims_at(&self, to: To, ctx: Ctx) -> Vec<Aim> {
        match to {
            To::Target => ctx.target.map(Aim::Near).into_iter().collect(),
            To::Random => vec![Aim::Random],
            To::All => self.present().rev().map(Aim::Only).collect(),
        }
    }

    fn whom(&mut self, to: To, ctx: Ctx) -> Vec<usize> {
        match to {
            To::Target => ctx.target.and_then(|target| self.stand_in(target)).into_iter().collect(),
            To::Random => self.random_guest().into_iter().collect(),
            To::All => self.present().collect(),
        }
    }

    pub(super) fn inner(&mut self, effects: &'static [Do], ctx: Ctx) {
        self.first(effects.iter().map(|effect| Step::Do(effect, ctx)));
    }

    pub(super) fn effect(&mut self, effect: &'static Do, ctx: Ctx) {
        let sized = |fight: &Self, n: N| fight.sized(ctx.card.as_ref(), n);
        match *effect {
            Do::Hit(to, n) => self.hits(to, sized(self, n), 1, 1, ctx),
            Do::Hits(to, n, times) => {
                self.hits(to, sized(self, n), self.number(times), 1, ctx);
            }
            Do::HitDeep(n) => self.hits(To::Target, sized(self, n), 1, 2, ctx),
            Do::Feed(to, n) => self.feeds(to, sized(self, n), 1, ctx),
            Do::Feeds(to, n, times) => self.feeds(to, sized(self, n), self.number(times), ctx),

            Do::Block(n) => self.get_block(Who::Cook, sized(self, n)),
            Do::Heal(n) => self.heal(Who::Cook, self.number(n)),
            Do::Hurt(n) => self.lose_health(Who::Cook, self.number(n)),
            Do::Gain(status, n) => self.give(Who::Cook, status, self.number(n)),
            Do::Cleanse => {
                for (status, amount) in self.body.stuck.clone() {
                    if status.def().bad {
                        self.change(Who::Cook, status, -amount);
                    }
                }
            }
            Do::Coins(n) => self.get_coins(self.number(n)),

            Do::Give(to, status, n) => {
                let amount = self.number(n);
                for guest in self.whom(to, ctx) {
                    self.give(Who::Guest(guest), status, amount);
                }
            }
            Do::DoubleBurning(to) => {
                for guest in self.whom(to, ctx) {
                    let fire = self.guests[guest].body.amount(S::Burning);
                    self.give(Who::Guest(guest), S::Burning, fire);
                }
            }

            Do::Heat(n) => self.get_heat(self.number(n)),
            Do::Draw(n) => self.draw_cards(self.number(n)),
            Do::Toss(n) => {
                let count = self.number(n) as usize;
                self.open(Why::Toss, count, count, ctx);
            }
            Do::TossFor(most, each) => self.open(Why::TossFor(each), 0, most as usize, ctx),
            Do::Make(id, n, pile) => {
                self.first(repeat_n(Step::Make(id, pile), self.number(n) as usize));
            }
            Do::Take(pile, n) => {
                let count = self.number(n) as usize;
                self.open(Why::Take(pile), count, count, ctx);
            }

            Do::CookAll(n) => self.cook_all(self.number(n) as u8),
            Do::FinishAll => self.finish_all(),
            Do::Burner(n) => self.more_burners(self.number(n)),

            Do::SpendEdge(inner) => {
                self.first([Step::SpendEdge]);
                self.inner(inner, ctx);
            }

            Do::Forage(n) => self.forage(self.number(n)),
            Do::ForageFull => self.forage((HAND - self.hand.len()) as i32),
            Do::Learn => self.learn_one(),
            Do::TossFinds(each) => {
                let finds: Vec<u32> = self
                    .hand
                    .iter()
                    .filter(|card| card.def().kind == Kind::Find)
                    .map(|card| card.uid)
                    .collect();
                for uid in finds {
                    self.toss(uid);
                    self.inner(each, ctx);
                }
            }
            // The fight looks up what the mushroom means before the card is played.
            Do::Mushroom(_) => {}

            Do::Layer(layer, n) => {
                self.first(repeat_n(Step::Layer(layer), self.number(n) as usize));
            }
            Do::RandomLayers(n) => {
                for _ in 0..self.number(n) {
                    let layer = self.rng.pick(&Layer::ALL);
                    self.add_layer(layer);
                }
            }
            Do::CopyTop(n) => {
                if let Some(top) = self.cake.last().copied() {
                    self.first(repeat_n(Step::Layer(top), self.number(n) as usize));
                }
            }
            Do::Slice => self.slice(ctx),
            Do::Cut => self.cut(ctx, false, false),
            Do::CutForAll => self.cut(ctx, true, false),
            Do::CutAndKeep => self.cut(ctx, false, true),
            Do::DoubleCake => {
                let cake = self.cake.clone();
                self.first(cake.into_iter().map(Step::Layer));
            }

            Do::Plates(n) => self.get_plates(self.number(n)),
            Do::Throw(to, most, n) => {
                let count = self.take_plates(self.number(most));
                self.hits(to, sized(self, n), count, 1, ctx);
            }
            Do::ThrowAll(to, n) => {
                let count = self.take_plates(self.plates);
                self.hits(to, sized(self, n), count, 1, ctx);
            }
            Do::Wash(most, n) => {
                let count = self.take_plates(self.number(most));
                self.get_block(Who::Cook, count * sized(self, n));
            }
            Do::DropPile(n) => {
                let count = self.take_plates(self.plates);
                let damage = count * sized(self, n);
                self.tell(Event::PileFell);
                self.hits(To::All, damage, i32::from(damage > 0), 1, ctx);
            }

            Do::If(cond, inner) => {
                if self.holds(cond) {
                    self.inner(inner, ctx);
                }
            }
            Do::Either(cond, yes, no) => {
                let inner = if self.holds(cond) { yes } else { no };
                self.inner(inner, ctx);
            }
        }
    }
}
