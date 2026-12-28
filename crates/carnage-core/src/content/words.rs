//! The words that texts put into brackets, and what they mean.

/// Every word has one meaning. The help page shows them in this order.
pub static WORDS: &[(&str, &str)] = &[
    // The table
    ("Heat", "Cards cost Heat. You have 3 in every turn, and the fire gives 1 more."),
    ("Block", "Stops damage. Yours is gone when your next turn starts."),
    (
        "Feed",
        "Takes hunger away. Block does not stop it. A guest that does not eat takes half of it \
         as damage.",
    ),
    ("Humble", "A guest that eats and has half of its health or less. Food counts double for it."),
    (
        "Dish",
        "Goes on the stove. It is raw, then done, then burnt. Serving it is free, and you \
         choose when.",
    ),
    (
        "Portion",
        "How often you can serve a dish. What is left keeps cooking. A spice works with the \
         last one.",
    ),
    ("Habit", "Stays and works until the end of the fight."),
    ("Toss", "Throw a card from your hand away."),
    ("Used up", "The card is gone until the end of the fight."),
    ("Mess", "A useless card that somebody put into your cards. It is gone after the fight."),
    // What sticks to somebody
    ("Edge", "Your next hit deals that much more damage. Every hit takes 1 Edge away."),
    ("Anger", "Every hit deals that much more damage."),
    ("Burning", "Loses that much health at the end of the turn. Then half of the fire goes out."),
    ("Salted", "The next hit deals 3 more damage. Every hit takes 1 away."),
    ("Limp", "Its next hit deals half the damage. Every hit takes 1 away."),
    ("Stuck", "Does nothing this turn. Its plan waits."),
    ("Lid", "The next hit does nothing."),
    ("Crust", "Gives that much Block at the end of the turn."),
    ("Warm", "Heals that much at the end of the turn. Then there is 1 less."),
    ("Chilled", "That much less Heat next turn."),
    ("Tangled", "Your next card costs 1 more. Every card takes 1 away."),
    ("Foam", "That much of your Block stays when your turn starts. Then half of the foam is gone."),
    // Moss
    ("Forage", "Brings that many random finds into your hand."),
    ("Find", "A small free card from the forest. It is gone when you play it or toss it."),
    (
        "Mushroom",
        "A find that nobody knows. Play it once, and you know for the rest of the run what it \
         does.",
    ),
    // Luc
    (
        "Cake",
        "Every layer counts 1 more for each layer below it. When a guest hurts you, the top \
         layer falls off.",
    ),
    ("Cut", "Serves the whole cake from the bottom to the top. Then it is gone."),
    ("Sponge", "A layer. Feeds a guest 4."),
    ("Cream", "A layer. Gives you 5 Block."),
    ("Jam", "A layer. Hits a guest for 5 damage."),
    ("Caramel", "A layer. Gives a guest 3 Burning."),
    ("Candle", "A layer. Hits all guests for 3 damage."),
    // Olli
    (
        "Plates",
        "Olli gets one whenever a dish is served. At 10 plates the pile falls, and everybody \
         takes 1 damage for each plate, Olli too.",
    ),
];

/// The meaning of a word in brackets. A text may use it in lower case or as a plural.
pub fn meaning(word: &str) -> Option<(&'static str, &'static str)> {
    let find = |word: &str| WORDS.iter().find(|(name, _)| name.eq_ignore_ascii_case(word)).copied();
    find(word).or_else(|| find(word.strip_suffix('s')?)).or_else(|| find(&format!("{word}s")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::cards::{CardId, Layer, State};
    use crate::content::guests::GuestId;
    use crate::content::sauces::SauceId;
    use crate::content::status::Status;
    use crate::fight::{BURNERS, Card, HEAT, PILE, SALT};
    use crate::text;

    fn words_of(text: &str) -> Vec<&str> {
        text.split('[').skip(1).filter_map(|rest| rest.split(']').next()).collect()
    }

    #[test]
    fn every_word_in_a_text_has_a_meaning() {
        let mut texts: Vec<String> = SauceId::ALL.iter().map(|id| text::sauce(*id)).collect();
        let moves = GuestId::all().flat_map(|guest| guest.def().moves);
        texts.extend(moves.map(|own| text::deeds(own.does)));
        for id in CardId::all() {
            let card = Card::new(0, id, None);
            texts.push(text::card(&card, None));
            for state in [State::Raw, State::Done, State::Burnt] {
                texts.push(text::dish(&card, state, None));
            }
        }
        for text in &texts {
            for word in words_of(text) {
                assert!(meaning(word).is_some(), "[{word}] is not explained: {text}");
            }
        }
    }

    #[test]
    fn words_say_the_same_numbers_as_the_rules() {
        for layer in Layer::ALL {
            let (_, text) = meaning(layer.name()).expect("every layer is explained");
            assert!(text.contains(&layer.base().to_string()), "{text}");
        }
        for status in Status::ALL.iter().filter(|status| status.is_word()) {
            assert!(meaning(status.name()).is_some(), "{status:?}");
        }
        for (word, number) in [("Heat", HEAT), ("Plates", PILE), ("Salted", SALT)] {
            let (_, text) = meaning(word).expect("it is explained");
            assert!(text.contains(&number.to_string()), "{text}");
        }
        assert!(meaning("burners").is_none() && BURNERS == 2);
    }
}
