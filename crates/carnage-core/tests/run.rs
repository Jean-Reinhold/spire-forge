//! The way through the house: doors, rooms, coins and stored runs.

use carnage_core::content::cooks::CookId;
use carnage_core::content::guests::Floor;
use carnage_core::content::sauces::SauceId;
use carnage_core::content::tools::ToolId;
use carnage_core::fight::{Act, Outcome};
use carnage_core::run::{Choice, NO_ROOM, Refusal, Room, Run, Stage, Thing};

/// A run that has left the lunch box behind.
fn start(cook: CookId, seed: u64) -> Run {
    let mut run = Run::new(cook, 0, seed);
    run.choose(Choice::Gift(0)).expect("there is a gift");
    if run.pick.is_some() {
        pick_any(&mut run);
    }
    assert!(matches!(run.stage, Stage::Doors(_)));
    run
}

fn pick_any(run: &mut Run) {
    let wish = run.pick.expect("a card is asked for").wish;
    let place = run.deck.iter().position(|card| run.suits(wish, card)).expect("one card fits");
    run.choose(Choice::Pick(place)).expect("it can be chosen");
}

/// Opens a room of this kind, wherever the run is.
fn open(run: &mut Run, room: Room) {
    run.stage = Stage::Doors(vec![room]);
    run.choose(Choice::Door(0)).expect("the door opens");
}

/// Ends the fight as if the cook had won it.
fn win(run: &mut Run) {
    let fight = run.fight_mut().expect("there is a fight");
    fight.outcome = Some(Outcome::Won);
    run.choose(Choice::GoOn).expect("the fight is over");
}

fn doors(run: &Run) -> &[Room] {
    match &run.stage {
        Stage::Doors(doors) => doors,
        other => panic!("no doors but {other:?}"),
    }
}

#[test]
fn a_new_floor_starts_with_light_guests() {
    for seed in 0..20 {
        let run = start(CookId::Berta, seed);
        for door in doors(&run) {
            let Room::Guests(guests) = door else { panic!("{door:?} in the first hour") };
            assert!(Floor::Cellar.light().contains(&guests.as_slice()));
        }
        assert_eq!(doors(&run).len(), 3);
    }
}

#[test]
fn an_opened_room_is_gone_and_the_others_go_back() {
    let mut run = start(CookId::Berta, 3);
    let house = run.house.clone();
    let opened = doors(&run)[1].clone();
    run.choose(Choice::Door(1)).expect("the door opens");
    assert_eq!(run.house.len(), house.len() - 1);
    let count = |rooms: &[Room]| rooms.iter().filter(|room| **room == opened).count();
    assert_eq!(count(&run.house), count(&house) - 1);
}

#[test]
fn the_small_stove_shows_up_before_dinner() {
    for seed in 0..20 {
        let mut run = start(CookId::Moss, seed);
        run.hour = Floor::Cellar.hours() - 1;
        open(&mut run, Room::Shop);
        run.choose(Choice::GoOn).expect("the shop closes");
        assert!(doors(&run).contains(&Room::Stove));
        open(&mut run, Room::Shop);
        run.choose(Choice::GoOn).expect("the shop closes");
        assert_eq!(doors(&run), [Room::Dinner(run.boss)]);
    }
}

#[test]
fn a_boss_opens_the_way_to_the_next_floor() {
    let mut run = start(CookId::Olli, 5);
    run.health = 10;
    let boss = run.boss;
    open(&mut run, Room::Dinner(boss));
    win(&mut run);
    let Stage::Loot(loot) = &run.stage else { panic!("a boss leaves something") };
    assert_eq!(loot.tools.len(), 3);
    run.choose(Choice::TakeTool(1)).expect("one tool goes along");
    assert_eq!(run.choose(Choice::TakeTool(0)), Err(Refusal::NoSuchThing));
    let sleep = run.sleep();
    assert_eq!(sleep, (run.max - 10) * 7 / 10);
    run.choose(Choice::GoOn).expect("the stairs are free");
    assert_eq!((run.floor, run.hour), (Floor::Kitchen, 1));
    assert_eq!(run.health, 10 + sleep);
    run.stars = 3;
    assert!(run.sleep() * 2 <= run.max - run.health);
}

#[test]
fn after_a_fight_there_is_a_card_or_a_meal_but_not_both() {
    let mut run = start(CookId::Berta, 8);
    run.health = 20;
    run.choose(Choice::Door(0)).expect("the door opens");
    win(&mut run);
    let cards = run.deck.len();
    run.choose(Choice::Eat).expect("there is something to eat");
    assert!(run.health > 20);
    assert_eq!(run.choose(Choice::TakeCard(0)), Err(Refusal::NoSuchThing));
    assert_eq!(run.deck.len(), cards);
}

#[test]
fn crumb_sells_everything_once_and_for_the_price_on_it() {
    let mut run = start(CookId::Luc, 4);
    run.coins = 1_000;
    open(&mut run, Room::Shop);
    let Stage::Shop(shop) = run.stage.clone() else { panic!("the shop is open") };
    let cards = run.deck.len();
    run.choose(Choice::BuyCard(0)).expect("the card is for sale");
    assert_eq!((run.coins, run.deck.len()), (1_000 - shop.cards[0].price, cards + 1));
    assert_eq!(run.choose(Choice::BuyCard(0)), Err(Refusal::NoSuchThing));

    let coins = run.coins;
    run.choose(Choice::BuyRemoval).expect("Crumb takes a card");
    assert_eq!(run.coins, coins, "nothing is paid before the card is chosen");
    pick_any(&mut run);
    assert_eq!((run.coins, run.deck.len()), (coins - shop.removal.price, cards));
    assert_eq!(run.choose(Choice::BuyRemoval), Err(Refusal::NoSuchThing));

    run.coins = 0;
    assert_eq!(run.choose(Choice::BuyTool(0)), Err(Refusal::TooExpensive));
}

#[test]
fn a_loyalty_card_makes_everything_cheaper() {
    let mut run = start(CookId::Luc, 4);
    let before = run.price(100);
    run.tools.push(ToolId::LoyaltyCard);
    assert!(run.price(100) < before);
}

#[test]
fn the_small_stove_works_once_and_not_for_a_spice_that_was_put_back() {
    let mut run = start(CookId::Berta, 6);
    run.health = 20;
    open(&mut run, Room::Stove);
    run.choose(Choice::Season(0)).expect("there is a spice");
    run.choose(Choice::Cancel).expect("no card after all");
    run.choose(Choice::Season(0)).expect("the stove is still warm");
    pick_any(&mut run);
    assert!(run.deck.iter().any(|card| card.spice.is_some()));
    assert_eq!(run.choose(Choice::Rest), Err(Refusal::NotNow));
    assert_eq!(run.health, 20);
}

#[test]
fn a_story_goes_on_after_its_end_was_read() {
    let mut run = start(CookId::Moss, 9);
    run.coins = 200;
    open(&mut run, Room::Story);
    assert_eq!(run.choose(Choice::GoOn), Err(Refusal::NotNow));
    run.choose(Choice::Answer(0)).expect("there is an answer");
    if run.pick.is_some() {
        pick_any(&mut run);
    }
    assert_eq!(run.choose(Choice::Answer(0)), Err(Refusal::NotNow));
    run.choose(Choice::GoOn).expect("the story is over");
    assert!(!matches!(run.stage, Stage::Story(_)));
}

#[test]
fn the_pantry_gives_one_thing() {
    for seed in 0..12 {
        let mut run = start(CookId::Olli, seed);
        open(&mut run, Room::Pantry);
        let Stage::Pantry(things) = run.stage.clone() else { panic!("the pantry is open") };
        assert_eq!(things.len(), 3);
        run.choose(Choice::TakeThing(0)).expect("it goes along");
        if matches!(things[0], Thing::Spice(_)) {
            pick_any(&mut run);
        }
        assert!(matches!(run.stage, Stage::Doors(_)));
    }
}

#[test]
fn a_sauce_without_room_becomes_coins() {
    let mut run = start(CookId::Berta, 4);
    run.sauces = vec![Some(SauceId::Gravy), Some(SauceId::Gravy), None];
    let coins = run.coins;
    run.stage = Stage::Pantry(vec![Thing::Sauces(SauceId::Honey, SauceId::Ketchup)]);
    run.choose(Choice::TakeThing(0)).expect("it is there");
    assert_eq!(run.sauces[2], Some(SauceId::Honey));
    assert_eq!(run.coins, coins + NO_ROOM);
}

#[test]
fn nobody_rests_for_nothing() {
    let mut run = start(CookId::Berta, 6);
    open(&mut run, Room::Stove);
    assert_eq!((run.rest(), run.choose(Choice::Rest)), (0, Err(Refusal::NotNow)));
    run.health = run.max - 5;
    assert_eq!(run.rest(), 5);
    run.choose(Choice::Rest).expect("the stove is warm");
    assert_eq!(run.health, run.max);
}

#[test]
fn a_stored_fight_goes_on_where_it_was() {
    let mut run = start(CookId::Moss, 11);
    run.choose(Choice::Door(0)).expect("the door opens");
    run.choose(Choice::Act(Act::Stoke(0))).expect("a card burns");
    run.choose(Choice::Act(Act::EndTurn)).expect("the turn ends");
    let text = serde_json::to_string(&run).expect("a run can be stored");
    let mut back: Run = serde_json::from_str(&text).expect("and loaded");
    assert!(back.fight().is_none());
    back.restore();
    assert_eq!(format!("{:?}", back.fight()), format!("{:?}", run.fight()));
    // Both go on in the same way.
    for run in [&mut run, &mut back] {
        run.choose(Choice::Act(Act::EndTurn)).expect("the turn ends");
    }
    assert_eq!(format!("{:?}", back.fight()), format!("{:?}", run.fight()));
}

#[test]
fn nothing_works_after_the_end() {
    let mut run = start(CookId::Berta, 1);
    run.choose(Choice::GiveUp).expect("everybody may go home");
    assert!(run.is_over());
    assert_eq!(run.choose(Choice::GoOn), Err(Refusal::NotNow));
    assert_eq!(run.choose(Choice::GiveUp), Err(Refusal::NotNow));
}
