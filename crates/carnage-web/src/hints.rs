//! What the Mother explains, and when. She says every thing once, at the moment when it
//! matters for the first time.

use carnage_core::content::cards::{Kind, State};
use carnage_core::content::cooks::CookId;
use carnage_core::fight::{Act, Fight};
use carnage_core::progress::Hint;
use carnage_core::run::{Choice, Run, Stage, Wish};

/// Everything that she could explain now, the most important thing first.
pub fn due(run: &Run) -> impl Iterator<Item = Hint> + use<> {
    let mut due = Vec::new();
    if matches!(run.pick, Some(pick) if matches!(pick.wish, Wish::Season(_))) {
        due.push(Hint::Spice);
    }
    match (&run.stage, run.fight()) {
        (Stage::Fight(_), Some(fight)) if fight.is_players_turn() => at_table(fight, &mut due),
        (Stage::Doors(_), _) => due.push(Hint::Doors),
        _ => {}
    }
    due.into_iter()
}

fn at_table(fight: &Fight, due: &mut Vec<Hint>) {
    due.push(Hint::Play);
    due.push(Hint::Signs);
    let has = |kind: Kind| fight.hand.iter().any(|card| card.def().kind == kind);
    let cooks = |state: State| {
        let mut dishes = fight.stove.iter().filter_map(|burner| burner.dish);
        dishes.any(|dish| fight.state_of(&dish) == state)
    };
    if cooks(State::Done) {
        due.push(Hint::Serve);
    }
    if has(Kind::Dish) {
        due.push(Hint::Stove);
    }
    if fight.present().any(|guest| fight.guests[guest].is_humble()) {
        due.push(Hint::Humble);
    }
    let stuck = fight.hand.iter().all(|card| fight.can_play(card).is_err());
    if stuck && !fight.hand.is_empty() && fight.can_stoke().is_ok() {
        due.push(Hint::Fire);
    }
    if fight.turn >= 2 {
        due.push(match fight.cook {
            CookId::Berta => Hint::Edge,
            CookId::Moss => Hint::Finds,
            CookId::Luc => Hint::Cake,
            CookId::Olli => Hint::Plates,
        });
        due.push(Hint::Hand);
        if fight.present().any(|guest| fight.guests[guest].appetite > 0) {
            due.push(Hint::Hunger);
        }
    }
}

/// Whether the player did what she talked about. At the end of a turn, she stops talking.
pub fn is_followed(hint: Hint, choice: &Choice) -> bool {
    match (hint, choice) {
        (Hint::Play, Choice::Act(Act::Play(..)))
        | (Hint::Serve, Choice::Act(Act::Serve(..)))
        | (Hint::Fire, Choice::Act(Act::Stoke(_)))
        | (Hint::Doors, Choice::Door(_))
        | (Hint::Spice, Choice::Pick(_)) => true,
        (_, choice) => *choice == Choice::Act(Act::EndTurn),
    }
}

/// What she says.
pub fn text(hint: Hint) -> &'static str {
    match hint {
        Hint::Play => {
            "Cards cost [Heat], and you have 3 in every turn. Tap a card to look at it. Tap it \
             again to play it, or drag it to a guest."
        }
        Hint::Signs => {
            "The big sign says what a guest does this turn, and the small one says what it does \
             after that. The number is the damage that really arrives."
        }
        Hint::Stove => {
            "This one is a [dish]. Put it on the stove today and serve it when it is done. Raw is \
             weak, and burnt is a pity."
        }
        Hint::Serve => "Something is done, dear. Tap the pan and serve it. That costs nothing.",
        Hint::Fire => {
            "Nothing left to pay with? Put a card into the fire. It gives 1 [Heat], once in every \
             turn."
        }
        Hint::Hand => {
            "Cards that you do not play stay in your hand. You draw until you hold 5, so keep \
             only the good ones."
        }
        Hint::Hunger => {
            "Most of them are only hungry. [Feed] a guest until the lower bar is empty, and it \
             leaves with a tip."
        }
        Hint::Humble => {
            "Look, half of its health is gone. Now it is [humble], and food counts double."
        }
        Hint::Doors => {
            "The house deals doors like cards. You open one, and the others go back into the \
             deck. Something light is best on an empty stomach."
        }
        Hint::Spice => {
            "A spice stays on its card until the end of the run. Every card has room for only \
             one, so take your time."
        }
        Hint::Edge => {
            "Berta has [Edge]. Every hit uses all of it and takes 1 away. One big cut or many \
             small ones, that is the question."
        }
        Hint::Finds => {
            "Moss brings [finds]. They are free, and they are gone when you use them. Try a \
             [mushroom] when it cannot hurt."
        }
        Hint::Cake => {
            "Luc bakes a [cake]. The higher a layer sits, the more it does. When somebody bites \
             him, the top one falls off."
        }
        Hint::Plates => {
            "Olli piles up [plates]. Throw them or wash them. At 10 the pile falls, and it falls \
             on everybody."
        }
    }
}

/// The part of the page that she points at, for the style sheet.
pub fn anchor(hint: Hint) -> &'static str {
    match hint {
        Hint::Play | Hint::Hand | Hint::Finds => "hand",
        Hint::Signs => "signs",
        Hint::Stove | Hint::Serve => "stove",
        Hint::Fire => "fire",
        Hint::Hunger | Hint::Humble => "bars",
        Hint::Doors => "doors",
        Hint::Spice => "cards",
        Hint::Edge | Hint::Cake | Hint::Plates => "cook",
    }
}
