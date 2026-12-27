//! The cake of Luc. Every layer counts 1 more for each layer below it.

use crate::content::cards::Layer;
use crate::content::status::Status as S;

use super::{Aim, CAKE, Ctx, Event, Fight, Step, Who};

impl Fight {
    /// What the layer at this place does when the cake is cut now.
    pub fn layer_value(&self, place: usize) -> i32 {
        self.cake[place].base() + place as i32 + self.body.amount(S::Perfectionist)
    }

    pub(super) fn add_layer(&mut self, layer: Layer) {
        if self.cake.len() < CAKE {
            self.cake.push(layer);
            self.tell(Event::LayerOn(layer));
        }
    }

    /// A bite makes the table shake.
    pub(super) fn layer_falls(&mut self) {
        if self.body.has(S::SteadyHands) || self.body.has(S::CakeStand) {
            return;
        }
        if let Some(layer) = self.cake.pop() {
            self.tell(Event::LayerFell(layer));
        }
    }

    /// Serves the whole cake from the bottom to the top.
    pub(super) fn cut(&mut self, ctx: Ctx, all: bool, keep: bool) {
        let steps: Vec<Step> = (0..self.cake.len())
            .map(|place| {
                let value = self.layer_value(place);
                Step::ServeLayer(self.cake[place], value, ctx.target, all)
            })
            .collect();
        if !keep {
            self.cake.clear();
        }
        self.first(steps);
    }

    /// Serves only the top layer.
    pub(super) fn slice(&mut self, ctx: Ctx) {
        let Some(top) = self.cake.len().checked_sub(1) else { return };
        let value = self.layer_value(top);
        let layer = self.cake[top];
        self.cake.pop();
        self.first([Step::ServeLayer(layer, value, ctx.target, false)]);
    }

    pub(super) fn serve_layer(
        &mut self,
        layer: Layer,
        value: i32,
        target: Option<usize>,
        all: bool,
    ) {
        self.tell(Event::LayerServed(layer));
        let whom: Vec<usize> = if all || layer == Layer::Candle {
            self.present().collect()
        } else {
            target.and_then(|target| self.stand_in(target)).into_iter().collect()
        };
        match layer {
            Layer::Cream => self.get_block(Who::Cook, value),
            Layer::Sponge => {
                self.first(
                    whom.into_iter().map(|guest| Step::Feed(Aim::Only(guest), value, false)),
                );
            }
            Layer::Jam | Layer::Candle => {
                self.first(whom.into_iter().map(|guest| Step::Strike(Aim::Only(guest), value, 1)));
            }
            Layer::Caramel => {
                self.first(
                    whom.into_iter().map(|guest| Step::Give(Who::Guest(guest), S::Burning, value)),
                );
            }
        }
    }
}
