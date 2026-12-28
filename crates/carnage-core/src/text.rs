//! The texts of cards, dishes, sauces and signs.
//!
//! They are written from the same tables that the rules carry out, so text and rule cannot
//! disagree. A text has a little markup for the shell: `[Edge]` is a word that can be
//! explained, and `{+9}` or `{-3}` is a number that is higher or lower than usual.

use crate::content::cards::{Cond, Count, Do, N, Pile, State, To};
use crate::content::guests::Deed;
use crate::content::sauces::SauceId;
use crate::content::status::Status as S;
use crate::content::words::meaning;
use crate::fight::{Card, Fight};

/// What the text of a card depends on.
struct Writer<'a> {
    card: Option<&'a Card>,
    /// The fight in which the card is, if there is one.
    fight: Option<&'a Fight>,
}

/// What a card does when it is played.
pub fn card(card: &Card, fight: Option<&Fight>) -> String {
    let writer = Writer { card: Some(card), fight };
    let def = card.def();
    let does = fight.map_or(def.does, |fight| fight.effects_of(card));
    let mut text = writer.sentences(does);
    if !def.nags.is_empty() {
        let nags = writer.sentences(def.nags);
        add(&mut text, &format!("At the end of your turn in your hand: {nags}"));
    }
    if def.used_up {
        add(&mut text, "[Used up].");
    }
    text
}

/// What a dish does in one of its states.
pub fn dish(card: &Card, state: State, fight: Option<&Fight>) -> String {
    let Some(cooking) = &card.def().dish else { return String::new() };
    let text = Writer { card: Some(card), fight }.sentences(cooking.does(state));
    if text.is_empty() { "Nothing.".to_owned() } else { text }
}

pub fn sauce(id: SauceId) -> String {
    effects(id.def().does)
}

/// Effects that belong to no card.
pub fn effects(does: &[Do]) -> String {
    Writer { card: None, fight: None }.sentences(does)
}

/// What a guest is about to do. The damage is on the sign already, so it is not said again.
pub fn deeds(deeds: &[Deed]) -> String {
    let texts: Vec<String> = deeds.iter().filter_map(deed).collect();
    texts.join(" ")
}

/// The text without its markup.
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(sign) = chars.next() {
        match sign {
            '[' | ']' | '}' => {}
            '{' => {
                chars.next();
            }
            sign => out.push(sign),
        }
    }
    out
}

fn add(text: &mut String, more: &str) {
    if !text.is_empty() {
        text.push(' ');
    }
    text.push_str(more);
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        // A word in brackets: its first letter comes after the bracket.
        Some('[') => format!("[{}", capital(chars.as_str())),
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// "2 cards" or "a card".
fn cards(count: i32) -> String {
    if count == 1 { "a card".to_owned() } else { format!("{count} cards") }
}

fn times(count: i32) -> String {
    match count {
        2 => " twice".to_owned(),
        count => format!(", {count} times"),
    }
}

fn pile(pile: Pile) -> &'static str {
    match pile {
        Pile::Hand => "your hand",
        Pile::Draw => "your draw pile",
        Pile::Discard => "your discard pile",
        Pile::Gone => "the cards that are used up",
    }
}

fn counted(what: Count) -> &'static str {
    match what {
        Count::Edge => "[Edge]",
        Count::Hand => "other card in your hand",
        Count::Finds => "[find] in your hand",
        Count::Layers => "layer of your [cake]",
        Count::Plates => "[plate]",
    }
}

/// Puts the words of the rules into brackets in a text that was written by hand. Such a word
/// starts with a capital letter.
pub fn marked(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(start) = rest.find(|sign: char| sign.is_ascii_uppercase()) {
        let (before, from) = rest.split_at(start);
        let end = from.find(|sign: char| !sign.is_ascii_alphabetic()).unwrap_or(from.len());
        let (word, after) = from.split_at(end);
        out.push_str(before);
        // In the middle of a word, or in brackets already.
        let inside = out.ends_with(|sign: char| sign == '[' || sign.is_alphanumeric());
        if !inside && meaning(word).is_some() {
            out.push('[');
            out.push_str(word);
            out.push(']');
        } else {
            out.push_str(word);
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

impl Writer<'_> {
    fn sentences(&self, effects: &[Do]) -> String {
        effects.iter().map(|effect| self.sentence(effect)).collect::<Vec<_>>().join(" ")
    }

    fn sentence(&self, effect: &Do) -> String {
        match effect {
            // Habits and the like: the sentence of the status says it all.
            Do::Gain(status, N::Is(amount)) if !status.is_word() => marked(&status.text(*amount)),
            effect => format!("{}.", capital(&self.clause(effect))),
        }
    }

    fn clauses(&self, effects: &[Do]) -> String {
        effects.iter().map(|effect| self.clause(effect)).collect::<Vec<_>>().join(" and ")
    }

    // Numbers

    /// A number that the table says, next to the one that counts now.
    fn shown(now: i32, printed: i32) -> String {
        match now.cmp(&printed) {
            std::cmp::Ordering::Less => format!("{{-{now}}}"),
            std::cmp::Ordering::Equal => now.to_string(),
            std::cmp::Ordering::Greater => format!("{{+{now}}}"),
        }
    }

    fn size(&self, printed: i32) -> i32 {
        match (self.fight, self.card) {
            (Some(fight), card) => fight.size(card, printed),
            (None, Some(card)) => card.sizes(printed),
            (None, None) => printed,
        }
    }

    /// Food or Block: a number, and what is counted on top of it.
    fn amount(&self, n: N) -> (String, String) {
        let number = |printed: i32| Self::shown(self.size(printed), printed);
        match n {
            N::Is(value) => (number(value), String::new()),
            N::Per(each, what) => {
                (number(each), format!(" for each {}{}", counted(what), self.total(n)))
            }
            N::Plus(base, each, what) => (
                number(base),
                format!(", and {each} more for each {}{}", counted(what), self.total(n)),
            ),
        }
    }

    /// In a fight, a card that counts something says what comes out.
    fn total(&self, n: N) -> String {
        let Some(fight) = self.fight else { return String::new() };
        format!(" ({})", fight.sized(self.card, n) - self.itself(n))
    }

    /// A card in the hand does not count itself.
    fn itself(&self, n: N) -> i32 {
        let (Some(fight), Some(card)) = (self.fight, self.card) else { return 0 };
        let in_hand = fight.hand.iter().any(|own| own.uid == card.uid);
        match n {
            N::Per(each, Count::Hand) | N::Plus(_, each, Count::Hand) if in_hand => each,
            _ => 0,
        }
    }

    /// The damage of a hit: a number, and what is counted on top of it.
    fn damage(&self, n: N, edges: i32) -> (String, String) {
        let hit = |printed: i32| {
            let sized = self.size(printed);
            let now = self.fight.map_or(sized, |fight| {
                let extra = self.card.map_or(0, |card| fight.extra_of(card));
                fight.hit_now(sized + extra, edges)
            });
            Self::shown(now, printed)
        };
        match n {
            N::Is(value) => (hit(value), String::new()),
            N::Per(each, what) => (hit(each), format!(" for each {}", counted(what))),
            N::Plus(base, each, what) => {
                (hit(base), format!(", and {each} more for each {}", counted(what)))
            }
        }
    }

    // Effects

    fn clause(&self, effect: &Do) -> String {
        let number = |n: N| self.fight.map_or_else(|| n.printed(), |fight| fight.number(n));
        match *effect {
            Do::Hit(to, n) => {
                let (damage, more) = self.damage(n, 1);
                match to {
                    To::Target => format!("deal {damage} damage{more}"),
                    To::All => format!("deal {damage} damage to all guests{more}"),
                    To::Random => format!("deal {damage} damage to a random guest{more}"),
                }
            }
            Do::Hits(to, n, count) => {
                let (damage, _) = self.damage(n, 1);
                let to = match to {
                    To::Target => "",
                    To::All => " to all guests",
                    To::Random => " to a random guest",
                };
                match count {
                    N::Is(count) => format!("deal {damage} damage{to}{}", times(count)),
                    N::Per(_, what) | N::Plus(_, _, what) => format!(
                        "deal {damage} damage{to} once for each {}{}",
                        counted(what),
                        self.total(count)
                    ),
                }
            }
            Do::HitDeep(n) => {
                format!("deal {} damage. [Edge] counts twice", self.damage(n, 2).0)
            }
            Do::Feed(to, n) => {
                let (food, more) = self.amount(n);
                match to {
                    To::Target => format!("[feed] a guest {food}{more}"),
                    To::All => format!("[feed] all guests {food}{more}"),
                    To::Random => format!("[feed] a random guest {food}{more}"),
                }
            }
            Do::Feeds(to, n, count) => {
                let who = match to {
                    To::Target => "a guest",
                    To::All => "all guests",
                    To::Random => "a random guest",
                };
                format!("[feed] {who} {}{}", self.amount(n).0, times(number(count)))
            }

            Do::Block(n) => {
                let (block, more) = self.amount(n);
                format!("get {block} [Block]{more}")
            }
            Do::Heal(n) => {
                let (health, more) = match n {
                    N::Is(value) => (value, String::new()),
                    N::Per(each, what) | N::Plus(_, each, what) => {
                        (each, format!(" for each {}{}", counted(what), self.total(n)))
                    }
                };
                format!("heal {health} health{more}")
            }
            Do::Hurt(n) => format!("lose {} health", number(n)),
            Do::Gain(status, n) => format!("get {} [{}]", number(n), status.name()),
            Do::Cleanse => "everything bad on you goes away".to_owned(),
            Do::Coins(n) => format!("get {} coins", number(n)),

            Do::Give(to, status, n) => {
                let who = match to {
                    To::Target => "a guest",
                    To::All => "all guests",
                    To::Random => "a random guest",
                };
                format!("give {who} {} [{}]", number(n), status.name())
            }
            Do::DoubleBurning(to) => match to {
                To::Target | To::Random => "double the [Burning] of a guest".to_owned(),
                To::All => "double the [Burning] of all guests".to_owned(),
            },

            Do::Heat(n) => format!("get {} [Heat]", number(n)),
            Do::Draw(n) => format!("draw {}", cards(number(n))),
            Do::Toss(n) => format!("[toss] {}", cards(number(n))),
            Do::TossFor(most, each) => {
                format!("[toss] up to {}. {} for each", cards(most), capital(&self.clauses(each)))
            }
            Do::Make(id, n, to) => {
                let name = id.def().name;
                let what = match number(n) {
                    1 => format!("a {name}"),
                    count => format!("{count} {name}"),
                };
                format!("put {what} into {}", pile(to))
            }
            Do::Take(from, n) => {
                format!("take {} from {} into your hand", cards(number(n)), pile(from))
            }

            Do::CookAll(n) => match number(n) {
                1 => "everything on the stove cooks 1 turn".to_owned(),
                turns => format!("everything on the stove cooks {turns} turns"),
            },
            Do::FinishAll => "every raw [dish] on the stove is done".to_owned(),
            Do::Burner(n) => match number(n) {
                1 => "you have 1 more burner".to_owned(),
                count => format!("you have {count} more burners"),
            },

            Do::SpendEdge(inner) => {
                format!("{}. Then all your [Edge] is gone", self.clauses(inner))
            }

            Do::Forage(n) => format!("[forage] {}", number(n)),
            Do::ForageFull => "[forage] until your hand is full".to_owned(),
            Do::Learn => "learn what one [mushroom] does".to_owned(),
            Do::TossFinds(each) => format!(
                "[toss] all [finds] in your hand. {} for each",
                capital(&self.clauses(each))
            ),
            Do::Mushroom(_) => "nobody knows what this [mushroom] does. Try it".to_owned(),

            Do::Layer(layer, n) => match number(n) {
                1 => format!("put a layer of [{}] on your [cake]", layer.name()),
                count => format!("put {count} layers of [{}] on your [cake]", layer.name()),
            },
            Do::RandomLayers(n) => format!("put {} random layers on your [cake]", number(n)),
            Do::CopyTop(n) => {
                format!("put the top layer on your [cake]{} more", times(number(n)))
            }
            Do::Slice => "serve only the top layer of your [cake]".to_owned(),
            Do::Cut => "[cut] your [cake]".to_owned(),
            Do::CutForAll => {
                "[cut] your [cake]. Everything that it does to a guest, it does to all of them"
                    .to_owned()
            }
            Do::CutAndKeep => "[cut] your [cake], but it stays whole".to_owned(),
            Do::DoubleCake => "put every layer of your [cake] on top of it once more".to_owned(),

            Do::Plates(n) => match number(n) {
                1 => "get a [plate]".to_owned(),
                count => format!("get {count} [plates]"),
            },
            Do::Throw(to, most, n) => {
                let what = match number(most) {
                    1 => "a [plate]".to_owned(),
                    most => format!("up to {most} [plates]"),
                };
                let to = if to == To::Random { " at random guests" } else { "" };
                format!("throw {what}{to}. {} damage for each", self.damage(n, 1).0)
            }
            Do::ThrowAll(to, n) => {
                let to = if to == To::Random { " at random guests" } else { "" };
                format!("throw all [plates]{to}. {} damage for each", self.damage(n, 1).0)
            }
            Do::Wash(most, n) => format!(
                "wash up to {} [plates]. {} [Block] for each",
                number(most),
                self.amount(n).0
            ),
            Do::DropPile(n) => {
                format!("drop all [plates]. All guests take {} damage for each", self.amount(n).0)
            }

            Do::If(cond, inner) => format!("{}, {}", condition(cond), self.clauses(inner)),
            Do::Either(cond, yes, no) => format!(
                "{}. {}, {} instead",
                self.clauses(no),
                capital(&condition(cond)),
                self.clauses(yes)
            ),
        }
    }
}

fn condition(cond: Cond) -> String {
    match cond {
        Cond::HasEdge(least) => format!("if you have {least} [Edge] or more"),
        Cond::HasPlates(least) => format!("if you have {least} [plates] or more"),
        Cond::SomebodyLeft => "if a guest leaves".to_owned(),
    }
}

fn deed(deed: &Deed) -> Option<String> {
    Some(match *deed {
        Deed::Hit(..) => return None,
        Deed::HitPer(_, S::Candles) => "One hit for each candle.".to_owned(),
        Deed::HitPer(..) => "One hit for each thing in the pot.".to_owned(),
        Deed::Block(amount) => format!("Gets {amount} [Block]."),
        Deed::BlockAll(amount) => format!("Gives all guests {amount} [Block]."),
        Deed::HealAll(amount) => format!("Heals {amount} health of all guests."),
        Deed::Gain(S::Candles, count) => format!("Lights {count} candles again."),
        Deed::Gain(S::Collects, 1) => "Puts another thing into the pot.".to_owned(),
        Deed::Gain(S::Collects, count) => format!("Puts {count} more things into the pot."),
        // Its own peculiarity: the sentence of the status says it all.
        Deed::Gain(status, amount) if !status.is_word() => marked(&status.text(amount)),
        Deed::Gain(status, amount) => format!("Gets {amount} [{}].", status.name()),
        Deed::GainAll(status, amount) => {
            format!("Gives all guests {amount} [{}].", status.name())
        }
        Deed::Lose(S::ShutTight) => "Opens.".to_owned(),
        Deed::Lose(S::Collects) => "Then the pot is empty.".to_owned(),
        Deed::Lose(status) => format!("Loses all [{}].", status.name()),
        Deed::Give(status, amount) => format!("Gives you {amount} [{}].", status.name()),
        Deed::Mess(id, count, to) => {
            format!("Puts {count} {} into {}.", id.def().name, pile(to))
        }
        Deed::Steal => "Takes the first [dish] from your stove and eats it.".to_owned(),
        Deed::ClearRaw => "Takes every raw [dish] from your stove.".to_owned(),
        Deed::Chill(burners, turns) => {
            let which = match burners {
                1 => "Your first warm burner is".to_owned(),
                4.. => "All your burners are".to_owned(),
                count => format!("Your first {count} warm burners are"),
            };
            let turns = if turns == 1 { "1 turn".to_owned() } else { format!("{turns} turns") };
            format!("{which} cold for {turns}.")
        }
        Deed::Pull(count) => {
            format!("The top {} of your draw pile are [used up].", cards(count))
        }
        Deed::Bring(_) => "Brings another guest.".to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::cards::CardId as C;
    use crate::content::spices::Spice;

    fn text(id: C, spice: Option<Spice>) -> String {
        card(&Card::new(0, id, spice), None)
    }

    #[test]
    fn a_card_says_what_it_does() {
        assert_eq!(text(C::KitchenKnife, None), "Deal 7 damage.");
        assert_eq!(text(C::KitchenKnife, Some(Spice::Salt)), "Deal {+10} damage.");
        assert_eq!(text(C::ChopChop, None), "Deal 4 damage twice.");
        assert_eq!(text(C::ThickApron, None), "Get 5 [Block], and 1 more for each [Edge].");
        assert_eq!(
            text(C::LastCut, None),
            "Deal 12 damage. If a guest leaves, get 2 [Heat] and draw 2 cards."
        );
        assert_eq!(
            text(C::Juggling, None),
            "Draw 2 cards. If you have 5 [plates] or more, draw 4 cards instead."
        );
        assert!(text(C::MorningHone, None).ends_with(" [Edge] at the start of your turn."));
        assert_eq!(marked("Heat for [Edge], and an Oven."), "[Heat] for [Edge], and an Oven.");
        assert_eq!(plain("Get {+9} [Block]."), "Get 9 Block.");
    }

    #[test]
    fn every_card_has_a_text_with_clean_markup() {
        for id in C::all() {
            let own = Card::new(0, id, None);
            let mut texts = vec![card(&own, None)];
            if id.def().dish.is_some() {
                texts = [State::Raw, State::Done, State::Burnt]
                    .map(|state| dish(&own, state, None))
                    .to_vec();
            }
            for text in texts {
                let name = id.def().name;
                assert!(!text.is_empty() || id == C::Soot, "{name} says nothing");
                assert!(!text.contains("..") && !text.contains("  "), "{name}: {text}");
                assert_eq!(text.matches('[').count(), text.matches(']').count(), "{name}");
                let first = plain(&text).chars().next();
                assert!(first.is_none_or(|sign| !sign.is_lowercase()), "{name}: {text}");
            }
        }
    }
}
