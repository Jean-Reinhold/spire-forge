//! Questions that a card or a sauce asks the player.

use crate::content::cards::{Do, Pile};

use super::{Card, Ctx, Fight, HAND, Refusal};

/// What happens with the chosen cards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    Toss,
    /// Something happens for each of them.
    TossFor(&'static [Do]),
    /// They go from this pile into the hand.
    Take(Pile),
}

#[derive(Clone, Debug)]
pub struct Ask {
    pub why: Why,
    pub choices: Vec<Card>,
    pub least: usize,
    pub most: usize,
    ctx: Ctx,
}

impl Ask {
    /// What the player reads above the choices.
    pub fn text(&self) -> String {
        let count = match (self.least, self.most) {
            (1, 1) => "a card".to_owned(),
            (_, 1) => "a card or none".to_owned(),
            (least, most) if least == most => format!("{most} cards"),
            (_, most) => format!("up to {most} cards"),
        };
        match self.why {
            Why::Toss | Why::TossFor(_) => format!("Toss {count}."),
            Why::Take(_) => format!("Take {count} into your hand."),
        }
    }
}

impl Fight {
    /// Asks the player, unless there is nothing to decide.
    pub(super) fn open(&mut self, why: Why, least: usize, most: usize, ctx: Ctx) {
        let (from, room) = match why {
            Why::Take(pile) => (pile, HAND - self.hand.len()),
            Why::Toss | Why::TossFor(_) => (Pile::Hand, HAND),
        };
        let choices = self.pile(from).clone();
        let most = most.min(choices.len()).min(room);
        let least = least.min(most);
        if most == 0 {
            return;
        }
        let forced = least == choices.len();
        if forced {
            self.decide(why, &choices, ctx);
        } else {
            self.ask = Some(Ask { why, choices, least, most, ctx });
        }
    }

    pub(super) fn answer(&mut self, places: &[usize]) -> Result<(), Refusal> {
        let ask = self.ask.as_ref().ok_or(Refusal::NotNow)?;
        let fits = (ask.least..=ask.most).contains(&places.len());
        let known = places.iter().all(|place| *place < ask.choices.len());
        let once = places.iter().enumerate().all(|(at, place)| !places[..at].contains(place));
        if !(fits && known && once) {
            return Err(Refusal::NoSuchThing);
        }
        let cards: Vec<Card> = places.iter().map(|place| ask.choices[*place]).collect();
        let (why, ctx) = (ask.why, ask.ctx);
        self.ask = None;
        self.decide(why, &cards, ctx);
        Ok(())
    }

    fn decide(&mut self, why: Why, cards: &[Card], ctx: Ctx) {
        for card in cards {
            match why {
                Why::Toss => self.toss(card.uid),
                Why::TossFor(each) => {
                    self.toss(card.uid);
                    self.inner(each, ctx);
                }
                Why::Take(pile) => {
                    if let Some(card) = self.take(pile, card.uid) {
                        self.put(card, Some(pile), Pile::Hand);
                    }
                }
            }
        }
    }
}
