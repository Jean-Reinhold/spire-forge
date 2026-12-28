//! What the bot chooses outside of a fight. It follows simple rules, like a player who has
//! read the guide once.

use carnage_core::content::cards::{Kind, Rarity};
use carnage_core::content::fates::Fate;
use carnage_core::content::guests::GuestId;
use carnage_core::content::spices::Spice;
use carnage_core::content::stories::Answer;
use carnage_core::content::tools::Tier;
use carnage_core::fight::{Card, DeckCard};
use carnage_core::run::{Choice, Room, Run, Source, Stage, Thing, Wish};

use crate::power::Power;

/// More cards than this make a deck slow.
const DECK: usize = 21;

pub fn decide(run: &Run) -> Choice {
    if let Some(pick) = run.pick {
        return pick_card(run, pick.wish, pick.source);
    }
    if let Some(place) = (0..run.sauces.len()).find(|place| run.can_drink(*place))
        && run.max - run.health > 25
    {
        return Choice::Drink(place);
    }
    match &run.stage {
        Stage::Lunch(gifts) => Choice::Gift(best(gifts, |gift| {
            gift.def().does.iter().map(|fate| fate_worth(run, *fate)).sum()
        })),
        Stage::Doors(doors) => Choice::Door(best(doors, |door| door_worth(run, door))),
        Stage::Loot(loot) => {
            if !loot.tools.is_empty() {
                return Choice::TakeTool(best(&loot.tools, |tool| tool_worth(run, *tool)));
            }
            if loot.sauce.is_some() && run.sauces.iter().any(Option::is_none) {
                return Choice::TakeSauce;
            }
            if let Some(spice) = loot.spice
                && run.deck.iter().any(|card| run.suits(Wish::Season(spice), card))
            {
                return Choice::TakeSpice;
            }
            if loot.cards.is_empty() {
                return Choice::GoOn;
            }
            let place = best(&loot.cards, |card| card_worth(run, *card));
            let hungry = (run.max - run.health) as f32 / run.max as f32;
            if card_worth(run, loot.cards[place]) > 3.0 + hungry * 4.0 || run.meal().is_none() {
                Choice::TakeCard(place)
            } else {
                Choice::Eat
            }
        }
        Stage::Stove(stove) if stove.used => Choice::GoOn,
        Stage::Stove(stove) => {
            let tired = run.health * 100 < run.max * 72 && run.rest() > 0;
            if stove.spices.is_empty() {
                if tired { Choice::Rest } else { Choice::GoOn }
            } else if tired {
                Choice::Rest
            } else {
                Choice::Season(best(&stove.spices, |spice| spice_worth(run, *spice)))
            }
        }
        Stage::Shop(shop) => {
            let mut offers: Vec<(f32, Choice)> = Vec::new();
            let mut offer = |worth: f32, price: i32, sold: bool, choice: Choice| {
                if !sold && run.can_pay(price).is_ok() {
                    offers.push((worth / run.price(price) as f32, choice));
                }
            };
            for (place, tool) in shop.tools.iter().enumerate() {
                let worth = tool_worth(run, tool.what) * 26.0;
                offer(worth, tool.price, tool.sold, Choice::BuyTool(place));
            }
            for (place, card) in shop.cards.iter().enumerate() {
                let worth = (card_worth(run, card.what) - 3.0) * 22.0;
                offer(worth, card.price, card.sold, Choice::BuyCard(place));
            }
            for (place, spice) in shop.spices.iter().enumerate() {
                let worth = spice_worth(run, spice.what) * 13.0;
                let fits = run.deck.iter().any(|card| card.takes(spice.what));
                offer(worth, spice.price, spice.sold || !fits, Choice::BuySpice(place));
            }
            if run.sauces.iter().any(Option::is_none) {
                for (place, sauce) in shop.sauces.iter().enumerate() {
                    offer(40.0, sauce.price, sauce.sold, Choice::BuySauce(place));
                }
            }
            if run.deck.iter().any(|card| is_plain(*card)) {
                offer(66.0, shop.removal.price, shop.removal.sold, Choice::BuyRemoval);
            }
            let good = offers.into_iter().filter(|(worth, _)| *worth > 0.8);
            good.max_by(|one, two| one.0.total_cmp(&two.0)).map_or(Choice::GoOn, |(_, best)| best)
        }
        Stage::Pantry(things) => Choice::TakeThing(best(things, |thing| match *thing {
            Thing::Tool(tool) => tool_worth(run, tool) * 1.6,
            Thing::Card(card) => card_worth(run, card),
            Thing::Sauces(..) => 4.5,
            Thing::Spice(spice) => spice_worth(run, spice),
            Thing::Coins(coins) => coins as f32 * 0.09,
        })),
        Stage::Story(tale) if tale.end.is_some() => Choice::GoOn,
        Stage::Story(tale) => Choice::Answer(best(tale.id.def().answers, |answer| {
            if answer.price() > run.coins { f32::MIN } else { answer_worth(run, answer) }
        })),
        Stage::Fight(_) | Stage::Over(_) => Choice::GoOn,
    }
}

fn best<T>(items: &[T], worth: impl Fn(&T) -> f32) -> usize {
    let worths = items.iter().map(worth).enumerate();
    worths.max_by(|one, two| one.1.total_cmp(&two.1)).map_or(0, |(place, _)| place)
}

fn is_plain(card: DeckCard) -> bool {
    let def = card.def();
    def.kind == Kind::Mess
        || (def.rarity == Rarity::Basic && def.dish.is_none() && card.spice.is_none())
}

/// How much of the health a table would cost. More than 1 is a bad idea.
fn danger(run: &Run, guests: &[GuestId]) -> f32 {
    let cards = run.deck.iter().map(|card| Card::new(0, card.id, card.spice));
    Power::of(cards).danger(guests) / run.health as f32
}

fn door_worth(run: &Run, room: &Room) -> f32 {
    let missing = 1.0 - run.health as f32 / run.max as f32;
    match room {
        Room::Guests(guests) => 9.0 - danger(run, guests) * 7.0,
        Room::Big(guests) => 14.0 - danger(run, guests) * 16.0,
        Room::Stove => 3.0 + missing * 13.0,
        Room::Shop => 3.0 + run.coins as f32 * 0.035,
        Room::Pantry => 8.0,
        Room::Story => 6.4,
        Room::Dinner(_) => 0.0,
    }
}

fn tool_worth(run: &Run, tool: carnage_core::content::tools::ToolId) -> f32 {
    use carnage_core::content::tools::ToolId as T;
    match tool.def().tier {
        Tier::Own | Tier::Common => 5.0,
        Tier::Uncommon => 6.5,
        Tier::Rare => 8.0,
        Tier::Signature => match tool {
            T::OpenKitchen | T::OldChimney => 7.0,
            T::BigStove => 5.0,
            T::GoldenFork => 9.0,
            T::CashRegister if run.floor as u8 >= 1 => 10.0,
            _ => 8.0,
        },
    }
}

fn card_worth(run: &Run, card: DeckCard) -> f32 {
    let def = card.def();
    let rarity = match def.rarity {
        Rarity::Basic | Rarity::Special => 2.0,
        Rarity::Common => 4.2,
        Rarity::Uncommon => 5.6,
        Rarity::Rare => 7.0,
    };
    let twins = run.deck.iter().filter(|own| own.id == card.id).count() as f32;
    let dishes = run.deck.iter().filter(|own| own.def().dish.is_some()).count();
    let kind = match def.kind {
        Kind::Dish if dishes >= 5 => -1.6,
        Kind::Dish => 0.9,
        Kind::Habit => 0.4,
        _ => 0.0,
    };
    let full = run.deck.len().saturating_sub(DECK - 5) as f32 * 0.45;
    let spice = if card.spice.is_some() { 1.5 } else { 0.0 };
    rarity + kind + spice - twins * 0.8 - full
}

fn spice_worth(run: &Run, spice: Spice) -> f32 {
    let fits = run.deck.iter().any(|card| card.takes(spice) && !is_plain(*card));
    let worth = match spice {
        Spice::Salt | Spice::Sugar | Spice::Cinnamon => 6.0,
        Spice::Thyme | Spice::Yeast | Spice::Vinegar => 5.0,
        Spice::Chili | Spice::Butter | Spice::Garlic => 4.5,
    };
    if fits { worth } else { worth - 1.5 }
}

/// How good it is to put this spice on this card.
fn season_worth(spice: Spice, card: DeckCard) -> f32 {
    use carnage_core::content::cards::Cost;
    let def = card.def();
    let portions = def.dish.as_ref().map_or(1.0, |dish| f32::from(dish.portions));
    let cost = match def.cost {
        Cost::Heat(cost) => cost as f32,
        Cost::None => 0.0,
    };
    let rarity = f32::from(def.rarity as u8);
    match spice {
        Spice::Salt => cost * 2.0 + rarity + portions * 0.4,
        Spice::Sugar => rarity * 1.5 + cost,
        Spice::Yeast => {
            if def.used_up {
                0.0
            } else {
                portions + 3.0 - cost
            }
        }
        Spice::Thyme => cost + rarity + portions,
        Spice::Vinegar => cost * 2.0 + if def.kind == Kind::Habit { 3.0 } else { 0.0 },
        Spice::Chili | Spice::Butter | Spice::Garlic | Spice::Cinnamon => {
            portions * 2.0 + 3.0
                - cost
                - if def.used_up || def.kind == Kind::Habit { 3.0 } else { 0.0 }
        }
    }
}

fn pick_card(run: &Run, wish: Wish, source: Source) -> Choice {
    let places = (0..run.deck.len()).filter(|place| run.suits(wish, &run.deck[*place]));
    let worth = |card: DeckCard| match wish {
        Wish::Season(spice) => season_worth(spice, card),
        Wish::Copy => card_worth(run, card),
        Wish::Remove => {
            // Messes first, and then the plain cards. Attacks go before Block.
            let kind = match card.def().kind {
                Kind::Mess => 20.0,
                Kind::Attack => 1.0,
                _ => 0.0,
            };
            kind - card_worth(run, card)
        }
    };
    let best = places.max_by(|one, two| worth(run.deck[*one]).total_cmp(&worth(run.deck[*two])));
    match best {
        Some(place) => Choice::Pick(place),
        None if source == Source::Lunch => Choice::GiveUp,
        None => Choice::Cancel,
    }
}

fn fate_worth(run: &Run, fate: Fate) -> f32 {
    let missing = (run.max - run.health) as f32;
    match fate {
        Fate::Coins(coins) => coins as f32 * 0.07,
        Fate::Heal(percent) => (run.max * percent / 100) as f32 * 0.3 * (missing / 30.0).min(1.0),
        Fate::Hurt(health) => -health as f32 * if run.health < 30 { 0.9 } else { 0.35 },
        Fate::MaxHealth(health) => health as f32 * 0.7,
        Fate::Tool(Tier::Common) => 6.5,
        Fate::Tool(_) => 8.5,
        Fate::Sauces(count) => count as f32 * 2.2,
        Fate::Card(card) if card.def().kind == Kind::Mess => -4.0,
        Fate::Card(_) => 4.0,
        Fate::RandomCard(Rarity::Rare) => 4.5,
        Fate::RandomCard(_) => 2.5,
        Fate::Shake(count) => count as f32 * 2.4,
        Fate::Fight => {
            if run.health * 2 > run.max {
                -2.0
            } else {
                -9.0
            }
        }
        Fate::Spice => 4.5,
        Fate::Remove(count) => f32::from(count) * 4.0,
        Fate::Copy => 4.0,
    }
}

fn answer_worth(run: &Run, answer: &Answer) -> f32 {
    let ends = answer.ends.iter().map(|end| {
        let sum: f32 = end.does.iter().map(|fate| fate_worth(run, *fate)).sum();
        sum * end.chance as f32 / 100.0
    });
    ends.sum()
}
