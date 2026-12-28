//! The rules of a fight, one by one.
//!
//! A deck of five cards or less is the first hand, so every test knows what it can play.
//! Numbers come from the tables where that is possible, so a change of the balance does not
//! break a test.

use carnage_core::content::cards::{CardId as C, Do, Layer, Meaning, N, State};
use carnage_core::content::cooks::CookId;
use carnage_core::content::guests::{Deed, GuestId as G};
use carnage_core::content::sauces::SauceId;
use carnage_core::content::spices::Spice;
use carnage_core::content::status::Status as S;
use carnage_core::content::tools::ToolId as T;
use carnage_core::fight::{
    Act, DeckCard, Exit, Fight, HOLD, Mushrooms, Outcome, PATIENCE, PILE, Refusal, SALT, Setup, TIP,
};
use carnage_core::rng::Rng;

const HEALTH: i32 = 60;

fn table(cook: CookId, deck: &[DeckCard], tools: &[T], guests: &[G]) -> Fight {
    let setup = Setup {
        cook,
        health: HEALTH,
        max: HEALTH,
        deck,
        tools,
        sauces: &[Some(SauceId::Toffee), None, None],
        guests,
        mushrooms: Mushrooms { meaning: Meaning::ALL, known: [false; 4] },
        candle: tools.contains(&T::CandleStub),
        stars: 0,
    };
    Fight::new(&setup, Rng::new(7))
}

fn sit(cook: CookId, deck: &[C], guests: &[G]) -> Fight {
    let deck: Vec<DeckCard> = deck.iter().map(|id| DeckCard::new(*id)).collect();
    table(cook, &deck, &[], guests)
}

fn place(fight: &Fight, id: C) -> usize {
    fight.hand.iter().position(|card| card.id == id).expect("the card is in the hand")
}

/// Plays a card at the first guest.
fn play(fight: &mut Fight, id: C) {
    let act = Act::Play(place(fight, id), Some(0));
    fight.act(&act).expect("the card can be played");
}

fn serve(fight: &mut Fight) {
    fight.act(&Act::Serve(0, Some(0))).expect("there is a dish on the first burner");
}

fn end(fight: &mut Fight) {
    fight.act(&Act::EndTurn).expect("the turn can end");
}

/// The health that the first guest loses while something happens.
fn hurt(fight: &mut Fight, happens: impl FnOnce(&mut Fight)) -> i32 {
    let before = fight.guests[0].body.health;
    happens(fight);
    before - fight.guests[0].body.health
}

fn eaten(fight: &mut Fight, happens: impl FnOnce(&mut Fight)) -> i32 {
    let before = fight.guests[0].hunger;
    happens(fight);
    before - fight.guests[0].hunger
}

fn damage(of: G, step: usize) -> i32 {
    match of.def().moves[step].does[0] {
        Deed::Hit(damage, times) => damage * times,
        ref other => panic!("{other:?} is no hit"),
    }
}

// The turn

#[test]
fn cards_stay_in_the_hand_and_at_least_one_new_card_comes() {
    let mut fight = sit(CookId::Berta, &[C::PotLid; 12], &[G::OldPotato]);
    assert_eq!(fight.hand.len(), HOLD);
    end(&mut fight);
    assert_eq!(fight.hand.len(), HOLD + 1);
    for _ in 0..3 {
        play(&mut fight, C::PotLid);
    }
    end(&mut fight);
    assert_eq!(fight.hand.len(), HOLD);
}

#[test]
fn block_is_gone_in_the_next_turn_except_for_foam() {
    let mut fight = sit(CookId::Olli, &[C::SoapBubbles, C::RubberGloves], &[G::Cork]);
    play(&mut fight, C::RubberGloves);
    play(&mut fight, C::SoapBubbles);
    let foam = fight.body.amount(S::Foam);
    assert!(fight.body.block > foam);
    end(&mut fight);
    assert_eq!(fight.body.block, foam);
}

#[test]
fn the_fire_takes_one_card_in_every_turn() {
    let mut fight = sit(CookId::Berta, &[C::PotLid; 5], &[G::OldPotato]);
    let heat = fight.heat;
    fight.act(&Act::Stoke(0)).expect("the first card burns");
    assert_eq!((fight.heat, fight.hand.len(), fight.discard.len()), (heat + 1, 4, 1));
    assert_eq!(fight.act(&Act::Stoke(0)), Err(Refusal::FireIsFull));
    end(&mut fight);
    fight.act(&Act::Stoke(0)).expect("the fire is hungry again");
}

#[test]
fn a_mess_is_gone_once_it_went_into_the_fire() {
    let mut fight = sit(CookId::Berta, &[C::Soot], &[G::OldPotato]);
    assert_eq!(fight.act(&Act::Play(0, None)), Err(Refusal::CannotBePlayed));
    fight.act(&Act::Stoke(0)).expect("soot burns");
    assert_eq!((fight.discard.len(), fight.gone.len()), (0, 1));
}

#[test]
fn a_card_that_aims_needs_a_guest_only_when_there_are_two() {
    let deck = [C::KitchenKnife; 2];
    let mut two = sit(CookId::Berta, &deck, &[G::Shrimp, G::Shrimp]);
    assert_eq!(two.act(&Act::Play(0, None)), Err(Refusal::NeedsTarget));
    let mut one = sit(CookId::Berta, &deck, &[G::Shrimp]);
    assert_eq!(one.act(&Act::Play(0, None)), Ok(()));
}

// The stove

#[test]
fn a_dish_is_raw_then_done_then_burnt() {
    let mut fight = sit(CookId::Berta, &[C::PorkChop], &[G::Stockpot]);
    let (ready, burns) = (1, 3);
    play(&mut fight, C::PorkChop);
    let state = |fight: &Fight| fight.stove[0].dish.map(|dish| fight.state_of(&dish));
    for turn in 0..=burns {
        let expected = match turn {
            t if t < ready => State::Raw,
            t if t < burns => State::Done,
            _ => State::Burnt,
        };
        assert_eq!(state(&fight), Some(expected), "after {turn} turns");
        end(&mut fight);
    }
}

#[test]
fn a_dish_leaves_the_stove_with_its_last_portion() {
    let mut fight = sit(CookId::Berta, &[C::SundayRoast], &[G::Stockpot]);
    play(&mut fight, C::SundayRoast);
    end(&mut fight);
    let portions = C::SundayRoast.def().dish.as_ref().map_or(0, |dish| dish.portions);
    for left in (0..portions).rev() {
        assert!(hurt(&mut fight, serve) > 0);
        assert_eq!(fight.stove[0].dish.map_or(0, |dish| dish.portions), left);
    }
    assert_eq!(fight.discard.len(), 1);
}

#[test]
fn a_third_dish_has_to_wait_for_a_burner() {
    let mut fight = sit(CookId::Moss, &[C::BoiledEgg; 3], &[G::OldPotato]);
    play(&mut fight, C::BoiledEgg);
    play(&mut fight, C::BoiledEgg);
    assert_eq!(fight.act(&Act::Play(0, None)), Err(Refusal::NoBurner));
    serve(&mut fight);
    play(&mut fight, C::BoiledEgg);
}

#[test]
fn nothing_cooks_on_a_cold_burner() {
    let mut fight = sit(CookId::Berta, &[C::PorkChop], &[G::Freezer]);
    play(&mut fight, C::PorkChop);
    // The first thing that the Freezer does is cold air.
    end(&mut fight);
    let age = |fight: &Fight| fight.stove[0].dish.map(|dish| dish.age);
    assert_eq!(age(&fight), Some(0));
    end(&mut fight);
    assert_eq!(age(&fight), Some(1));
}

// Beating and feeding

#[test]
fn a_full_guest_leaves_and_tips() {
    let mut fight = sit(CookId::Moss, &[C::PeaceOffering; 3], &[G::CellarMouse]);
    play(&mut fight, C::PeaceOffering);
    assert_eq!(fight.outcome, None);
    play(&mut fight, C::PeaceOffering);
    assert_eq!(fight.guests[0].gone, Some(Exit::Full));
    assert_eq!((fight.outcome, fight.coins), (Some(Outcome::Won), TIP));
}

#[test]
fn a_bite_makes_a_guest_less_hungry_and_block_prevents_both() {
    let bite = damage(G::OldPotato, 0);
    let mut open = sit(CookId::Berta, &[C::PotLid], &[G::OldPotato]);
    assert_eq!(eaten(&mut open, end), bite);
    assert_eq!(open.body.health, HEALTH - bite);

    let mut covered = sit(CookId::Berta, &[C::PotLid; 2], &[G::OldPotato]);
    play(&mut covered, C::PotLid);
    play(&mut covered, C::PotLid);
    assert_eq!(eaten(&mut covered, end), 0);
    assert_eq!(covered.body.health, HEALTH);
}

#[test]
fn food_counts_double_for_a_humble_guest() {
    let mut fight = sit(CookId::Moss, &[C::PeaceOffering; 2], &[G::Barrel]);
    assert_eq!(eaten(&mut fight, |f| play(f, C::PeaceOffering)), 8);
    fight.guests[0].body.health = fight.guests[0].body.max / 2;
    assert_eq!(eaten(&mut fight, |f| play(f, C::PeaceOffering)), 2 * 8);
}

#[test]
fn food_for_somebody_who_does_not_eat_is_half_as_much_damage() {
    let mut fight = sit(CookId::Moss, &[C::PeaceOffering], &[G::Cork]);
    assert_eq!(hurt(&mut fight, |f| play(f, C::PeaceOffering)), 8 / 2);
}

#[test]
fn guests_lose_their_patience_in_a_long_fight() {
    let mut fight = sit(CookId::Berta, &[C::PotLid], &[G::Freezer]);
    fight.body.health = 10_000;
    for _ in 1..PATIENCE {
        end(&mut fight);
    }
    assert!(!fight.guests[0].body.has(S::Anger));
    end(&mut fight);
    end(&mut fight);
    assert_eq!(fight.guests[0].body.amount(S::Anger), 2);
}

#[test]
fn a_candle_stub_saves_a_cook_once() {
    let deck = [DeckCard::new(C::BlackHorn)];
    let mut fight = table(CookId::Moss, &deck, &[T::CandleStub], &[G::Hearth]);
    fight.body.health = 1;
    play(&mut fight, C::BlackHorn);
    assert!(fight.body.health > 1 && fight.outcome.is_none());
    assert!(!fight.candle);
}

// Words

#[test]
fn every_hit_uses_edge_and_takes_one_away() {
    let mut fight = sit(CookId::Berta, &[C::Whetstone, C::ChopChop], &[G::Stockpot]);
    play(&mut fight, C::Whetstone);
    let edge = fight.body.amount(S::Edge);
    // Two hits of 4.
    assert_eq!(hurt(&mut fight, |f| play(f, C::ChopChop)), 4 + edge + 4 + edge - 1);
    assert_eq!(fight.body.amount(S::Edge), edge - 2);
}

#[test]
fn salted_and_limp_last_for_a_number_of_hits() {
    let mut fight = sit(CookId::Berta, &[C::DryRub, C::ChopChop], &[G::Stockpot]);
    play(&mut fight, C::DryRub);
    let salted = fight.guests[0].body.amount(S::Salted);
    assert_eq!(hurt(&mut fight, |f| play(f, C::ChopChop)), 2 * (4 + SALT));
    assert_eq!(fight.guests[0].body.amount(S::Salted), salted - 2);
}

#[test]
fn half_of_the_fire_goes_out_after_it_burned() {
    let mut fight = sit(CookId::Moss, &[C::NettleWhip], &[G::Stockpot]);
    play(&mut fight, C::NettleWhip);
    let fire = fight.guests[0].body.amount(S::Burning);
    assert_eq!(hurt(&mut fight, end), fire);
    assert_eq!(fight.guests[0].body.amount(S::Burning), fire / 2);
}

#[test]
fn a_stuck_guest_keeps_its_plan() {
    let mut fight = sit(CookId::Berta, &[C::PotLid], &[G::OldPotato]);
    let plan = fight.guests[0].now;
    fight.act(&Act::Sauce(0, None)).expect("there is a toffee");
    assert_eq!(fight.signs()[0].now, None);
    end(&mut fight);
    assert_eq!((fight.guests[0].now, fight.body.health), (plan, HEALTH));
    end(&mut fight);
    assert!(fight.guests[0].now != plan && fight.body.health < HEALTH);
}

// The cooks

#[test]
fn a_layer_counts_more_the_higher_it_sits() {
    let deck = [C::SpongeCake, C::RaspberryJam, C::CutTheCake];
    let mut fight = sit(CookId::Luc, &deck, &[G::OldPotato]);
    play(&mut fight, C::SpongeCake);
    play(&mut fight, C::RaspberryJam);
    assert_eq!(fight.cake, [Layer::Sponge, Layer::Sponge, Layer::Jam]);
    let food = Layer::Sponge.base() + Layer::Sponge.base() + 1;
    let jam = Layer::Jam.base() + 2;
    let hunger = fight.guests[0].hunger;
    assert_eq!(hurt(&mut fight, |f| play(f, C::CutTheCake)), jam);
    assert_eq!(hunger - fight.guests[0].hunger, food);
    assert_eq!(fight.cake.len(), 0);
}

#[test]
fn a_bite_knocks_the_top_layer_off() {
    let mut fight = sit(CookId::Luc, &[C::SpongeCake], &[G::OldPotato]);
    play(&mut fight, C::SpongeCake);
    end(&mut fight);
    assert_eq!(fight.cake.len(), 1);
}

#[test]
fn the_pile_falls_on_everybody() {
    let mut fight = sit(CookId::Olli, &[C::StackUp; 4], &[G::Stockpot]);
    for _ in 0..3 {
        play(&mut fight, C::StackUp);
    }
    let before = fight.plates;
    assert!(before < PILE);
    let fallen = hurt(&mut fight, |f| play(f, C::StackUp));
    assert!(fallen >= PILE);
    assert_eq!((fight.plates, HEALTH - fight.body.health), (0, fallen));
}

#[test]
fn a_bad_mushroom_is_bad_only_once() {
    // In these tests, the Black Horn is the bad one.
    let mut fight = sit(CookId::Moss, &[C::BlackHorn; 2], &[G::Stockpot]);
    play(&mut fight, C::BlackHorn);
    let sick = HEALTH - fight.body.health;
    assert!(sick > 0 && fight.mushrooms.known[3]);
    assert!(hurt(&mut fight, |f| play(f, C::BlackHorn)) > 0);
    assert_eq!(HEALTH - fight.body.health, sick);
}

// Spices

#[test]
fn spices_change_what_a_card_does() {
    let spiced = |id: C, spice: Spice| DeckCard { id, spice: Some(spice) };
    let deck = [
        spiced(C::KitchenKnife, Spice::Sugar),
        spiced(C::ButterKnife, Spice::Yeast),
        spiced(C::PotLid, Spice::Butter),
    ];
    // The Barrel does not get Block in its first two turns.
    let mut fight = table(CookId::Berta, &deck, &[], &[G::Barrel]);
    let heat = fight.heat;
    play(&mut fight, C::KitchenKnife);
    assert_eq!(fight.heat, heat);
    play(&mut fight, C::PotLid);
    assert_eq!(fight.body.block, 6 + 3);
    let first = hurt(&mut fight, |f| play(f, C::ButterKnife));
    end(&mut fight);
    end(&mut fight);
    let second = hurt(&mut fight, |f| play(f, C::ButterKnife));
    assert!(second > first, "{first}, then {second}");
}

#[test]
fn vinegar_brings_a_card_into_the_first_hand_and_makes_it_free() {
    let mut deck = vec![DeckCard::new(C::PotLid); 30];
    deck[0] = DeckCard { id: C::PrimeRib, spice: Some(Spice::Vinegar) };
    let fight = table(CookId::Berta, &deck, &[], &[G::Stockpot]);
    let rib = fight.hand[place(&fight, C::PrimeRib)];
    assert_eq!(fight.cost_of(&rib), Some(0));
}

// Guests

#[test]
fn one_hit_shakes_only_so_much_off_a_jelly() {
    let mut fight = sit(CookId::Berta, &[C::BigCleaver], &[G::Aspic]);
    let most = fight.guests[0].body.amount(S::Wobbles);
    assert_eq!(hurt(&mut fight, |f| play(f, C::BigCleaver)), most);
}

#[test]
fn small_hits_do_almost_nothing_to_a_shell() {
    let mut fight = sit(CookId::Berta, &[C::FlickOfTheWrist, C::BigCleaver], &[G::Lobster]);
    assert_eq!(hurt(&mut fight, |f| play(f, C::FlickOfTheWrist)), 1);
    assert_eq!(hurt(&mut fight, |f| play(f, C::BigCleaver)), 14);
}

#[test]
fn a_pickle_gets_angry_when_the_other_one_leaves() {
    let mut fight = sit(CookId::Moss, &[C::PeaceOffering; 2], &[G::Dill, G::Will]);
    let twins = fight.guests[1].body.amount(S::Twins);
    play(&mut fight, C::PeaceOffering);
    play(&mut fight, C::PeaceOffering);
    assert_eq!(fight.guests[0].gone, Some(Exit::Full));
    assert_eq!(fight.guests[1].body.amount(S::Anger), twins);
}

#[test]
fn a_mouse_eats_the_dish_that_it_steals() {
    let mut fight = sit(CookId::Moss, &[C::ForestStew], &[G::CellarMouse]);
    end(&mut fight);
    fight.guests[0].hunger = fight.guests[0].appetite;
    play(&mut fight, C::ForestStew);
    assert!(eaten(&mut fight, end) > 0);
    // The card is not lost: it was reshuffled into the new hand.
    assert_eq!(fight.stove[0].dish, None);
    assert_eq!(fight.hand.len(), 1);
}

#[test]
fn a_mousetrap_snaps_at_the_first_attack() {
    let mut fight = sit(CookId::Berta, &[C::FlickOfTheWrist; 2], &[G::Mousetrap]);
    end(&mut fight);
    let snap = fight.guests[0].body.amount(S::IsSet);
    assert!(snap > 0);
    let before = fight.body.health;
    play(&mut fight, C::FlickOfTheWrist);
    assert_eq!(before - fight.body.health, snap);
    play(&mut fight, C::FlickOfTheWrist);
    assert_eq!(before - fight.body.health, snap);
}

#[test]
fn nothing_reaches_an_oyster_that_is_shut() {
    let deck = [C::KitchenKnife, C::PeaceOffering];
    let mut fight = sit(CookId::Berta, &deck, &[G::Oyster]);
    let (health, hunger) = (fight.guests[0].body.health, fight.guests[0].hunger);
    play(&mut fight, C::KitchenKnife);
    play(&mut fight, C::PeaceOffering);
    assert_eq!((fight.guests[0].body.health, fight.guests[0].hunger), (health, hunger));
    end(&mut fight);
    assert!(hurt(&mut fight, |f| play(f, C::KitchenKnife)) > 0);
}

#[test]
fn a_loud_noise_makes_a_souffle_fall_together() {
    let mut fight = sit(CookId::Berta, &[C::PrimeRib], &[G::Souffle]);
    play(&mut fight, C::PrimeRib);
    end(&mut fight);
    end(&mut fight);
    fight.guests[0].body.block = 0;
    let before = fight.guests[0].body.health;
    let hit = match C::PrimeRib.def().dish.map(|dish| dish.done) {
        Some([Do::Hit(_, N::Is(hit))]) => *hit,
        other => panic!("{other:?} is no hit"),
    };
    assert_eq!(hurt(&mut fight, serve), hit + (before - hit) / 2);
    assert!(!fight.guests[0].body.has(S::LightAsAir));
}

#[test]
fn a_hit_puts_a_candle_out_and_the_sign_shows_it() {
    let mut fight = sit(CookId::Berta, &[C::KitchenKnife], &[G::Candelabra]);
    let candles = fight.guests[0].body.amount(S::Candles) as usize;
    let hits = |fight: &Fight| fight.signs()[0].now.as_ref().map(|sign| sign.hits.len());
    assert_eq!(hits(&fight), Some(candles));
    play(&mut fight, C::KitchenKnife);
    assert_eq!(hits(&fight), Some(candles - 1));
}

#[test]
fn enough_damage_in_one_turn_lets_the_pressure_out_of_a_barrel() {
    let mut fight = sit(CookId::Berta, &[C::PotLid, C::BigCleaver, C::KitchenKnife], &[G::Barrel]);
    end(&mut fight);
    assert!(fight.guests[0].body.has(S::Anger));
    play(&mut fight, C::BigCleaver);
    assert!(fight.guests[0].body.has(S::Anger));
    play(&mut fight, C::KitchenKnife);
    assert!(!fight.guests[0].body.has(S::Anger));
}

#[test]
fn an_espresso_machine_moves_twice_in_every_second_turn() {
    let mut fight = sit(CookId::Berta, &[C::PotLid], &[G::EspressoMachine]);
    let first = fight.guests[0].now;
    assert!(!fight.signs()[0].both);
    end(&mut fight);
    assert_eq!(fight.guests[0].now, first + 1);
    assert!(fight.signs()[0].both);
    end(&mut fight);
    assert_eq!(fight.guests[0].now, first + 3);
}

#[test]
fn the_critic_wants_dishes_that_are_done() {
    let deck = [C::BoiledEgg; 2];
    let mut fight = sit(CookId::Moss, &deck, &[G::Critic]);
    let taste = fight.guests[0].body.amount(S::FineTaste);
    play(&mut fight, C::BoiledEgg);
    play(&mut fight, C::BoiledEgg);
    serve(&mut fight);
    assert_eq!(fight.guests[0].body.amount(S::Anger), taste);
    end(&mut fight);
    let done = eaten(&mut fight, |f| {
        f.act(&Act::Serve(1, None)).expect("the second egg is done");
    });
    assert_eq!(done, 2 * 5);
    assert_eq!(fight.guests[0].body.amount(S::Anger), taste);
}

#[test]
fn a_wedding_cake_falls_tier_by_tier() {
    let mut fight = sit(CookId::Berta, &[C::KitchenKnife], &[G::WeddingCake]);
    let tiers = fight.guests[0].body.amount(S::Tiers);
    let old = fight.guests[0].now;
    fight.guests[0].body.health = 1;
    play(&mut fight, C::KitchenKnife);
    let cake = &fight.guests[0];
    assert_eq!((cake.gone, cake.body.amount(S::Tiers)), (None, tiers - 1));
    assert_eq!(cake.body.health, cake.body.max);
    assert_ne!(cake.now, old);
}

#[test]
fn an_egg_breaks_when_nobody_hurries() {
    let mut fight = sit(CookId::Berta, &[C::PotLid], &[G::RawEgg, G::Stockpot]);
    for _ in 0..fight.guests[0].body.amount(S::Nervous) {
        assert_eq!(fight.guests[0].gone, None);
        end(&mut fight);
    }
    assert_eq!(fight.guests[0].gone, Some(Exit::Broken));
}

#[test]
fn the_hearth_feeds_on_the_draw_pile_until_it_is_full() {
    let mut fight = sit(CookId::Berta, &[C::PotLid; 20], &[G::Hearth]);
    let cards = fight.draw.len();
    end(&mut fight);
    let burnt = fight.gone.len();
    assert!(burnt > 0 && fight.draw.len() < cards);
    fight.guests[0].hunger = 1;
    end(&mut fight);
    assert_eq!((fight.guests[0].gone, fight.outcome), (Some(Exit::Full), Some(Outcome::Won)));
}

#[test]
fn nobody_sees_the_second_sign_through_the_steam() {
    let fight = sit(CookId::Berta, &[C::PotLid], &[G::Dumpling, G::OldPotato]);
    let signs = fight.signs();
    assert!(signs[0].now.is_some() && signs[0].then.is_none());
    assert!(signs[1].now.is_some() && signs[1].then.is_some());
}

#[test]
fn the_sign_counts_everything_that_changes_a_hit() {
    let deck = [C::BoiledEgg, C::KitchenTwine];
    let mut fight = sit(CookId::Berta, &deck, &[G::OldPotato]);
    let shown = |fight: &Fight| fight.incoming();
    let plain = damage(G::OldPotato, 0);
    let eyes = fight.guests[0].body.amount(S::ManyEyes);
    assert_eq!(shown(&fight), plain);
    play(&mut fight, C::BoiledEgg);
    assert_eq!(shown(&fight), plain + eyes);
    play(&mut fight, C::KitchenTwine);
    assert_eq!(shown(&fight), i32::midpoint(plain, eyes));
}
