//! How the bot fights: it tries whole turns on copies of the table, lets the guests answer,
//! and takes the turn that looks best afterwards.

use carnage_core::content::cards::{Do, Kind, N, State, To};
use carnage_core::content::guests::{Deed, Rank};
use carnage_core::content::status::Status as S;
use carnage_core::fight::{Act, Fight, Outcome, PILE};

/// What 1 damage to a guest is worth, next to 1 health of the cook.
const DAMAGE: f32 = 0.3;
/// What 1 food is worth. A guest eats less than it can take in hits.
const FOOD: f32 = 0.42;

/// Everything that the player can do now.
pub fn options(fight: &Fight) -> Vec<Act> {
    if let Some(ask) = &fight.ask {
        // The first cards, the last ones, and as few as possible.
        let all: Vec<usize> = (0..ask.choices.len()).collect();
        let mut some: Vec<Vec<usize>> =
            all.iter().filter(|_| ask.least <= 1 && ask.most >= 1).map(|one| vec![*one]).collect();
        some.push(all[..ask.most].to_vec());
        some.push(all[all.len() - ask.most..].to_vec());
        some.push(all[..ask.least].to_vec());
        return some.into_iter().map(Act::Choose).collect();
    }
    let present: Vec<usize> = fight.present().collect();
    let mut acts = vec![Act::EndTurn];
    let mut aimed = |aims: bool, act: &dyn Fn(Option<usize>) -> Act| {
        if aims {
            acts.extend(present.iter().map(|guest| act(Some(*guest))));
        } else {
            acts.push(act(None));
        }
    };
    for (place, card) in fight.hand.iter().enumerate() {
        // Two cards that are the same do the same.
        let twin = fight.hand[..place].iter().any(|other| {
            (other.id, other.spice, other.grown, other.free)
                == (card.id, card.spice, card.grown, card.free)
        });
        if twin {
            continue;
        }
        if fight.can_play(card).is_ok() {
            aimed(fight.aims(card), &|guest| Act::Play(place, guest));
        }
        if fight.can_stoke().is_ok() {
            aimed(false, &|_| Act::Stoke(place));
        }
    }
    for (place, burner) in fight.stove.iter().enumerate() {
        if let Some(dish) = &burner.dish {
            let aims = fight.serves(dish).iter().any(Do::aims);
            aimed(aims, &|guest| Act::Serve(place, guest));
        }
    }
    for (place, sauce) in fight.sauces.iter().enumerate() {
        if let Some(sauce) = sauce {
            aimed(sauce.aims(), &|guest| Act::Sauce(place, guest));
        }
    }
    acts
}

/// So many lines of play stay in the race.
const BEAM: usize = 5;
/// More acts than this are rare in one turn.
const DEPTH: usize = 14;

/// The acts of one turn, up to a point.
struct Line {
    table: Fight,
    acts: Vec<Act>,
    /// What the used sauces would be worth later.
    sauces: f32,
    worth: f32,
}

/// The best turn that the bot can find, without its end. For a question, only the answer.
pub fn plan(fight: &Fight) -> Vec<Act> {
    let boss = fight.guests.iter().any(|guest| guest.id.def().rank == Rank::Boss);
    let sauce = if boss { 2.5 } else { 7.0 };
    let still = if fight.ask.is_some() { f32::MIN } else { value(fight) + 0.05 };
    let mut best: (f32, Vec<Act>) = (still, Vec::new());
    let mut beam = vec![Line { table: fight.clone(), acts: Vec::new(), sauces: 0.0, worth: still }];
    for _ in 0..DEPTH {
        let mut next: Vec<Line> = Vec::new();
        for line in &beam {
            for act in options(&line.table) {
                let mut table = line.table.clone();
                if act == Act::EndTurn || table.act(&act).is_err() {
                    continue;
                }
                let used = if matches!(act, Act::Sauce(..)) { sauce } else { 0.0 };
                let sauces = line.sauces + used;
                let worth = value(&table) - sauces;
                let mut acts = line.acts.clone();
                acts.push(act);
                if worth > best.0 {
                    best = (worth, acts.clone());
                }
                if table.outcome.is_none() {
                    next.push(Line { table, acts, sauces, worth });
                }
            }
        }
        // The same cards in another order lead to the same table.
        next.sort_by(|one, two| two.worth.total_cmp(&one.worth));
        next.dedup_by(|one, two| {
            (one.worth - two.worth).abs() < 1e-3
                && one.table.heat == two.table.heat
                && one.table.hand.len() == two.table.hand.len()
        });
        next.truncate(BEAM);
        if next.is_empty() {
            break;
        }
        beam = next;
    }
    best.1
}

/// How good a table is for the cook if the turn ends now.
fn value(fight: &Fight) -> f32 {
    let mut fight = fight.clone();
    // Finish questions with the first cards.
    while let Some(ask) = &fight.ask {
        let places = (0..ask.most).collect();
        if fight.act(&Act::Choose(places)).is_err() {
            break;
        }
    }
    let hand = fight.hand.len() as f32;
    if fight.outcome.is_none() {
        let _ = fight.act(&Act::EndTurn);
    }
    match fight.outcome {
        Some(Outcome::Lost) => return -5_000.0,
        Some(Outcome::Won) => {
            let sauces = fight.sauces.iter().flatten().count() as f32;
            return 1_000.0 + fight.body.health as f32 * 1.2 + fight.coins as f32 * 0.2 + sauces;
        }
        None => {}
    }
    health(&fight) - guests(&fight) + stove(&fight) + things(&fight) + hand * 0.25
}

fn health(fight: &Fight) -> f32 {
    let health = fight.body.health as f32;
    // The last health is worth more than the first.
    let low = (24.0 - health).max(0.0);
    health * 1.1 - low * low * 0.06
}

/// What the guests at the table will still cost.
fn guests(fight: &Fight) -> f32 {
    let mut cost = 0.0;
    for guest in fight.present() {
        let guest = &fight.guests[guest];
        let body = &guest.body;
        let def = guest.id.def();
        let hits = |deed: &Deed| match deed {
            Deed::Hit(damage, times) => (*damage * *times) as f32,
            Deed::HitPer(damage, status) => (*damage * body.amount(*status).max(3)) as f32,
            Deed::Give(..) | Deed::GainAll(..) | Deed::Mess(..) | Deed::Bring(_) => 4.0,
            _ => 1.0,
        };
        let sum: f32 = def.moves.iter().flat_map(|own| own.does).map(hits).sum();
        let threat = sum / def.moves.len() as f32 + body.amount(S::Anger) as f32 * 1.5;

        // What is left on the shorter way.
        let tiers = (body.amount(S::Tiers) - 1).max(0) * body.max;
        let soon = body.amount(S::Burning) as f32 * 1.6 + body.amount(S::Salted) as f32 * 2.0;
        let beat =
            (((body.health + tiers) as f32 - soon).max(1.0) + body.block as f32 * 0.5) * DAMAGE;
        let feed = if guest.appetite > 0 { guest.hunger as f32 * FOOD } else { f32::MAX };
        let left = beat.min(feed) + beat.max(feed.min(200.0)) * 0.06;
        cost += 3.0 + left * (0.6 + threat * 0.055);
        cost -= body.amount(S::Limp) as f32 * threat * 0.25;
        cost -= body.amount(S::Stuck) as f32 * threat * 0.6;
    }
    cost
}

fn stove(fight: &Fight) -> f32 {
    let mut sum = 0.0;
    for burner in &fight.stove {
        let Some(dish) = &burner.dish else { continue };
        let Some(cooking) = &dish.card.def().dish else { continue };
        let size = |effects: &[Do]| -> f32 {
            effects.iter().map(|effect| worth(fight, effect, &dish.card)).sum()
        };
        let (ready, burns) = fight.turns_of(&dish.card);
        let portions = f32::from(dish.portions);
        sum += match fight.state_of(dish) {
            State::Raw => {
                let wait = f32::from(ready - dish.age);
                size(cooking.done) * portions * (0.97 - 0.09 * wait)
            }
            // The last turn before it burns is the best one to serve it.
            State::Done if burns - dish.age <= 1 => size(cooking.done) * portions * 0.93,
            State::Done => size(cooking.done) * portions * 0.96,
            State::Burnt => size(cooking.burnt) * portions * 0.85,
        };
    }
    sum
}

/// What an effect is worth, roughly.
pub fn worth(fight: &Fight, effect: &Do, card: &carnage_core::fight::Card) -> f32 {
    let many = fight.present().count() as f32;
    let eaters = fight.present().filter(|guest| fight.guests[*guest].appetite > 0).count() as f32;
    let reach = |to: To, count: f32| if to == To::All { count } else { 1.0 };
    let hungry = if eaters > 0.0 { 1.0 } else { 0.0 };
    match *effect {
        Do::Hit(to, n) => fight.sized(Some(card), n) as f32 * DAMAGE * reach(to, many),
        Do::Hits(to, n, times) => {
            let count = fight.number(times) as f32;
            fight.sized(Some(card), n) as f32 * count * DAMAGE * reach(to, many)
        }
        Do::Feed(to, n) => fight.sized(Some(card), n) as f32 * FOOD * reach(to, eaters) * hungry,
        Do::Block(n) => fight.sized(Some(card), n) as f32 * 0.6,
        Do::Heal(N::Is(n)) => n as f32,
        Do::Give(to, S::Burning, N::Is(n)) => n as f32 * 1.7 * DAMAGE * reach(to, many),
        Do::Give(to, _, N::Is(n)) => n as f32 * 1.2 * reach(to, many),
        Do::Plates(N::Is(n)) => n as f32,
        Do::Make(..) => -1.0,
        _ => 1.0,
    }
}

/// Everything that sticks to the cook, and the piles that only one cook has.
fn things(fight: &Fight) -> f32 {
    let body = &fight.body;
    let mut sum = body.block as f32 * 0.2;
    for (status, amount) in &body.stuck {
        let amount = *amount as f32;
        sum += amount
            * match status {
                S::Edge => 0.45,
                S::Anger => 5.0,
                S::Lid => 6.0,
                S::Warm => 2.4,
                S::Crust => 2.5,
                S::Foam => 0.6,
                S::Burning => -1.7,
                S::Salted => -1.2,
                S::Limp => -1.3,
                S::Tangled => -1.6,
                S::Chilled => -3.0,
                S::MorningHone => 3.0,
                S::CounterService => 1.2,
                S::GoodKnife | S::FortyYears | S::SharpEyes => 5.0,
                S::NettleHedge => 1.4,
                S::Squirrel => 1.2,
                S::OldForest => 1.6,
                S::SteadyHands => 5.0,
                S::CakeStand => 0.5,
                S::Proofing => 5.0,
                S::Perfectionist => 6.0,
                S::SweetTooth => 1.6,
                S::DishRack => 0.7,
                S::RinseCycle => 2.6,
                S::Clatter => 2.6,
                S::LongShift => 2.4,
                S::Unbreakable => 6.0,
                S::ConveyorBelt => 7.0,
                S::LongArms => 7.0,
                S::LowFlame => 1.2,
                S::HouseSpecial => 5.0,
                S::SlowCooker => 1.4,
                _ => 0.0,
            };
    }
    for place in 0..fight.cake.len() {
        sum += fight.layer_value(place) as f32 * 0.36;
    }
    let plates = fight.plates as f32;
    let room = (fight.pile_limit() - fight.plates) as f32;
    sum += plates * 1.1 - if room <= 2.0 { plates * 0.7 } else { 0.0 };
    sum += (fight.stove.len() as f32) * 4.0;
    sum += (fight.pile_limit() - PILE) as f32 * 0.1;
    for card in &fight.hand {
        sum += match card.def().kind {
            Kind::Mess => -1.4,
            Kind::Find => 1.6,
            _ => 0.0,
        };
    }
    sum
}
