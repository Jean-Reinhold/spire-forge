//! What a deck can do in a turn, in damage and in food. The bot needs it to see which way is
//! shorter: to beat a guest or to feed it.

use carnage_core::content::cards::{Cost, Do, Kind, Layer, N, To};
use carnage_core::content::guests::{Deed, GuestId};
use carnage_core::content::status::Status as S;
use carnage_core::fight::{Card, Fight};

/// Heat in a turn, with some of the cards that go into the fire.
const HEAT: f32 = 3.6;

#[derive(Clone, Copy, Debug)]
pub struct Power {
    pub damage: f32,
    pub food: f32,
}

impl Power {
    pub fn of(cards: impl Iterator<Item = Card>) -> Self {
        let (mut damage, mut food, mut heat) = (0.0, 0.0, 0.0);
        for card in cards {
            let def = card.def();
            let (does, portions) = match &def.dish {
                Some(dish) => (dish.done, f32::from(dish.portions)),
                None => (def.does, 1.0),
            };
            for effect in does {
                let (hurts, feeds) = size(&card, effect);
                damage += hurts * portions;
                food += feeds * portions;
            }
            if !matches!(def.cost, Cost::None) && def.kind != Kind::Habit {
                heat += card.printed_cost().unwrap_or(0).max(0) as f32 + 0.35;
            }
        }
        let turns = (heat / HEAT).max(0.5);
        Self { damage: (damage / turns).max(4.0), food: (food / turns).max(1.0) }
    }

    pub fn of_fight(fight: &Fight) -> Self {
        let dishes = fight.stove.iter().filter_map(|burner| burner.dish.map(|dish| dish.card));
        let cards = fight.hand.iter().chain(&fight.draw).chain(&fight.discard).copied();
        Self::of(cards.chain(dishes))
    }

    /// Turns until a guest leaves on the shorter way, and a little for the longer one.
    pub fn turns(&self, health: f32, max: f32, hunger: f32, eats: bool) -> f32 {
        // Food for somebody who does not eat is half as much damage.
        let thrown = if eats { 0.0 } else { self.food * 0.5 };
        let beat = health.max(0.5) / (self.damage + thrown);
        if !eats {
            return beat;
        }
        let until_humble = (health - max * 0.5).max(0.0) / self.damage;
        let feed = (hunger / self.food).min(until_humble + hunger * 0.5 / self.food);
        // The longer way still counts a little, so nothing useful stays in the hand.
        beat.min(feed) * 0.9 + beat.max(feed) * 0.1
    }

    /// Health that a table of guests will cost, before anybody has sat down.
    pub fn danger(&self, guests: &[GuestId]) -> f32 {
        let mut turns = 0.0;
        let mut danger = 0.0;
        // While the first guest is served, the others hit.
        for guest in guests {
            let def = guest.def();
            let tiers = def.traits.iter().find(|(status, _)| *status == S::Tiers);
            let health = def.health.1 * tiers.map_or(1, |(_, tiers)| *tiers);
            let (health, hunger) = ((health + def.block) as f32, def.hunger as f32);
            turns += self.turns(health, health, hunger, def.hunger > 0);
            danger += turns * threat(*guest, 0) * 0.45;
        }
        danger
    }
}

/// Damage of a guest in an average turn.
pub fn threat(guest: GuestId, anger: i32) -> f32 {
    let moves = guest.def().moves;
    let hits = |deed: &Deed| match deed {
        Deed::Hit(damage, times) => ((damage + anger) * times) as f32,
        Deed::HitPer(damage, _) => ((damage + anger) * 4) as f32,
        Deed::Give(S::Burning, fire) => *fire as f32 * 1.6,
        Deed::Give(..) | Deed::GainAll(..) | Deed::Mess(..) | Deed::Bring(_) => 4.0,
        Deed::Gain(S::Anger, amount) => *amount as f32 * 2.0,
        _ => 1.0,
    };
    moves.iter().flat_map(|own| own.does).map(hits).sum::<f32>() / moves.len() as f32
}

/// Damage and food of an effect.
fn size(card: &Card, effect: &Do) -> (f32, f32) {
    let sized = |n: N| {
        let more = match n {
            N::Is(_) => 0,
            N::Per(each, _) => each * 2,
            N::Plus(_, each, _) => each * 3,
        };
        (card.sizes(n.printed()) + more) as f32
    };
    let reach = |to: To| if to == To::All { 1.5 } else { 1.0 };
    let inner = |effects: &[Do], share: f32| {
        effects
            .iter()
            .map(|effect| size(card, effect))
            .fold((0.0, 0.0), |sum, one| (sum.0 + one.0 * share, sum.1 + one.1 * share))
    };
    match *effect {
        Do::Hit(to, n) => (sized(n) * reach(to), 0.0),
        Do::Hits(to, n, N::Is(times)) => (sized(n) * times as f32 * reach(to), 0.0),
        Do::Hits(to, n, _) => (sized(n) * 3.0 * reach(to), 0.0),
        Do::HitDeep(n) => (sized(n) + 3.0, 0.0),
        Do::Feed(to, n) => (0.0, sized(n) * reach(to)),
        Do::Feeds(to, n, times) => (0.0, sized(n) * times.printed() as f32 * reach(to)),
        Do::Give(to, S::Burning, n) => (n.printed() as f32 * 1.7 * reach(to), 0.0),
        Do::Give(to, S::Salted, n) => (n.printed() as f32 * 2.5 * reach(to), 0.0),
        Do::Gain(S::Edge, n) => (n.printed() as f32 * 1.2, 0.0),
        Do::Forage(n) => (n.printed() as f32 * 2.4, n.printed() as f32 * 0.6),
        Do::Layer(Layer::Sponge, n) => (0.0, n.printed() as f32 * 5.0),
        Do::Layer(Layer::Cream, _) => (0.0, 0.0),
        Do::Layer(_, n) => (n.printed() as f32 * 6.0, 0.0),
        Do::RandomLayers(n) | Do::CopyTop(n) => (n.printed() as f32 * 3.6, n.printed() as f32),
        Do::Throw(to, most, n) => (sized(n) * most.printed() as f32 * reach(to), 0.0),
        Do::ThrowAll(to, n) => (sized(n) * 4.0 * reach(to), 0.0),
        Do::DropPile(n) => (sized(n) * 7.0, 0.0),
        Do::SpendEdge(effects) | Do::If(_, effects) => inner(effects, 0.7),
        Do::Either(_, yes, no) => {
            let (yes, no) = (inner(yes, 0.5), inner(no, 0.5));
            (yes.0 + no.0, yes.1 + no.1)
        }
        _ => (0.0, 0.0),
    }
}
