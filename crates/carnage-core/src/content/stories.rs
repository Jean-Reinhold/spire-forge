//! What is under a covered dish: a short story and a decision.
//!
//! The page shows every possible end of an answer with its chance before the player decides.

use serde::{Deserialize, Serialize};

use super::cards::{CardId, Rarity};
use super::fates::Fate::{self, *};
use super::tools::Tier;

pub struct StoryDef {
    pub title: &'static str,
    pub text: &'static str,
    pub answers: &'static [Answer],
}

pub struct Answer {
    pub label: &'static str,
    /// One of these happens.
    pub ends: &'static [End],
}

pub struct End {
    /// Percent.
    pub chance: u32,
    pub text: &'static str,
    pub does: &'static [Fate],
}

impl Answer {
    /// The coins that the cook must have for it.
    pub fn price(&self) -> i32 {
        let costs = self.ends.iter().flat_map(|end| end.does).map(|fate| match fate {
            Coins(count) if *count < 0 => -count,
            _ => 0,
        });
        costs.max().unwrap_or(0)
    }
}

/// An answer with only one end.
const fn sure(text: &'static str, does: &'static [Fate]) -> End {
    End { chance: 100, text, does }
}

const fn maybe(chance: u32, text: &'static str, does: &'static [Fate]) -> End {
    End { chance, text, does }
}

macro_rules! stories {
    ($( $id:ident $title:literal $text:literal { $( $label:literal => [$($end:expr),*] )* } )*) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        pub enum StoryId { $( $id ),* }

        static STORIES: &[StoryDef] = &[ $( StoryDef {
            title: $title,
            text: $text,
            answers: &[ $( Answer { label: $label, ends: &[ $( $end ),* ] } ),* ],
        } ),* ];

        impl StoryId {
            pub const ALL: &[Self] = &[ $( Self::$id ),* ];
        }
    };
}

stories! {
    ColdOven "The Cold Oven"
        "An oven stands in the corner, cold and clean. Somebody has written on its door with a \
         finger: JUST FIVE MINUTES. There is a pillow inside."
    {
        "Lie down for five minutes" => [sure(
            "You sleep well. You wake up black from head to toe.",
            &[Heal(35), Card(CardId::Soot)]
        )]
        "Take the pillow" => [sure("It is a very good pillow.", &[MaxHealth(4)])]
    }

    MissingStep "A Recipe with a Hole"
        "The recipe has eleven steps, and a mouse has eaten step seven. Everything before it \
         looks wonderful. Everything after it looks difficult."
    {
        "Guess step seven" => [
            maybe(60, "It was butter. It is always butter.", &[RandomCard(Rarity::Rare)]),
            maybe(40, "It was not fire.", &[Hurt(9)])
        ]
        "Stop after step six" => [sure(
            "Half of a good thing is still a thing.",
            &[RandomCard(Rarity::Common), Heal(8)]
        )]
    }

    LostAndFound "Lost and Found"
        "A wooden box behind the counter. In it: an umbrella, one glove, a key that fits \
         nothing, and a good hat. Nobody has ever asked for any of it."
    {
        "Pay for something" => [sure(
            "You put the coins where the thing was. It seems fair.",
            &[Coins(-55), Tool(Tier::Uncommon)]
        )]
        "Take something and say nothing" => [sure(
            "It is yours now. So is the splinter from the box.",
            &[Tool(Tier::Common), Card(CardId::Splinter)]
        )]
        "Look only under the box" => [sure(
            "A few coins. Nobody has asked for those either.",
            &[Coins(18)]
        )]
    }

    TableNine "Table Nine"
        "An order slip is pinned to the wall. TABLE NINE, ONE SOUP. It has been there for so \
         long that the wall around it is darker."
    {
        "Bring something to table nine" => [sure(
            "You put it down and turn around. When you look back, the chair is warm.",
            &[Remove(1)]
        )]
        "Take the slip" => [sure(
            "It is worth something to somebody. To a mouse, probably.",
            &[Coins(30)]
        )]
    }

    HonestScale "The Honest Scale"
        "A kitchen scale looks at you. \"One of you is too heavy,\" it says. \"You or your \
         purse.\""
    {
        "Give it the purse" => [sure(
            "It nods. You stand a little straighter.",
            &[Coins(-50), MaxHealth(8)]
        )]
        "Give it a pound of yourself" => [sure(
            "It nods. The purse is heavier now. You are not.",
            &[Hurt(10), Coins(70)]
        )]
        "Do not be weighed" => [sure("\"Nobody ever wants to know,\" says the scale.", &[])]
    }

    GlassChoir "The Glass Choir"
        "Forty wine glasses stand on a shelf and hum. They are almost in tune. One of them \
         looks at you as if you knew the missing note."
    {
        "Sing it" => [
            maybe(
                55,
                "It is the right one. The shelf shakes with joy, and a small jar falls off.",
                &[Heal(10), Spice]
            ),
            maybe(
                45,
                "It is a different one. It is very quiet afterwards, and sharp.",
                &[Hurt(6), Card(CardId::Splinter)]
            )
        ]
        "Clap politely" => [sure("They bow. It sounds like a very small bell.", &[Heal(12)])]
    }

    SmallLift "The Lift in the Wall"
        "A bell rings in the wall. A small door opens, and behind it a small lift is waiting. \
         There is a note: SEND SOMETHING UP."
    {
        "Send a card up" => [sure(
            "It comes back with something else in it.",
            &[RandomCard(Rarity::Uncommon), Remove(1)]
        )]
        "Send coins up" => [sure(
            "It comes back and smells good.",
            &[Coins(-30), Sauces(2)]
        )]
        "Climb in" => [sure(
            "It was not made for this, and neither were you. But look what was stuck up there.",
            &[Hurt(12), Tool(Tier::Common)]
        )]
    }

    ThreeWalnuts "Crumb's Cousin"
        "A mouse with a green visor sits behind a matchbox. \"Crumb sells,\" it says. \"I play. \
         Put thirty coins down. There are sixty under one of these walnuts.\" All three walnuts \
         look guilty."
    {
        "Play" => [
            maybe(50, "It was the one on the left. The visor trembles.", &[Coins(30)]),
            maybe(50, "It was the one on the left. You took the other one.", &[Coins(-30)])
        ]
        "Eat the walnuts" => [sure(
            "There was nothing under any of them. The mouse has no words for this.",
            &[Heal(14)]
        )]
    }

    TheLetter "The Letter"
        "On the desk of the chef lies a letter without a stamp. \"To whoever comes after me,\" \
         it begins. The rest was written in a hurry."
    {
        "Read it to the end" => [sure(
            "It is about the stove. It gets darker and darker, and your eyes hurt.",
            &[Hurt(8), RandomCard(Rarity::Rare)]
        )]
        "Put a stamp on it" => [sure(
            "Somebody should. You feel better for the rest of the day.",
            &[Coins(-25), MaxHealth(5)]
        )]
        "Leave it closed" => [sure("It was not for you. Or it was.", &[])]
    }

    WrongLabels "The Spice Drawer"
        "Nine jars. Somebody has changed all of the labels, for fun or for revenge."
    {
        "Trust your nose" => [sure("You open one of them. That will do for something.", &[Spice])]
        "Shake the whole drawer" => [sure(
            "You sneeze for a while. When you can see again, some of your cards smell different.",
            &[Hurt(6), Shake(3)]
        )]
    }

    FlourStore "The Flour Store"
        "White sacks up to the ceiling. It is quiet in here, it is warm, and nobody has a \
         knife."
    {
        "Sleep" => [sure(
            "Somebody small goes through your pockets, very gently.",
            &[Heal(40), Coins(-20)]
        )]
        "Sit down, but keep your boots on" => [sure("That was nice.", &[Heal(15)])]
    }

    WhatIsMissing "What Is Missing?"
        "Somebody with a napkin over their eyes holds a spoon out to you. \"Just tell me what \
         is missing,\" they say."
    {
        "\"Salt.\"" => [
            maybe(
                60,
                "\"Salt,\" they say, and they weep. You get everything that is left.",
                &[Sauces(2)]
            ),
            maybe(40, "They throw the spoon. They were a professional.", &[Hurt(6)])
        ]
        "\"Nothing at all.\"" => [sure(
            "They take the napkin off and look at you for a long time. Then they shake your hand.",
            &[MaxHealth(3)]
        )]
    }

    MirrorSpoon "The Mirror in the Spoon"
        "A soup spoon, polished so well that you can see yourself. You are upside down. So are \
         your cards, and there is one more of them than there should be."
    {
        "Reach for the extra one" => [sure("It is cold for a moment. Then it is yours.", &[Copy])]
        "Turn the spoon around" => [sure("On the back, there is one less.", &[Remove(1)])]
    }

    PotOfNothing "The Pot of Nothing"
        "An empty pot stands on a low flame, and it smells wonderful. The longer you look, the \
         hungrier you get."
    {
        "Put coins into it" => [sure(
            "They sink. You wait. Something useful comes up.",
            &[Coins(-45), Tool(Tier::Common)]
        )]
        "Eat a plate of it" => [sure(
            "It tastes of every dinner that you were too late for.",
            &[Heal(22)]
        )]
    }

    StaffPhoto "The Staff Photo"
        "Everybody who ever worked here, in three rows. They smile, except for one at the back. \
         In the middle row there is a gap that is exactly as wide as you."
    {
        "Stand in the gap" => [sure(
            "You hold still until it is over. Your hands remember something new.",
            &[RandomCard(Rarity::Uncommon)]
        )]
        "Turn the picture around" => [sure(
            "On the back there is a list of who still owes whom. You owe nobody.",
            &[Coins(35)]
        )]
    }

    SleepingGuest "Somebody Big, Asleep"
        "Somebody big sleeps at the table with their head next to the plate. Under the plate \
         there is a tool, and it looks like a good one."
    {
        "Pull it out very slowly" => [
            maybe(60, "A snore, a pause, another snore. You have it.", &[Tool(Tier::Uncommon)]),
            maybe(
                40,
                "You have it. You also have their attention.",
                &[Tool(Tier::Uncommon), Fight]
            )
        ]
        "Put a blanket on them" => [sure(
            "You sit down next to them for a moment. It was a long day for everybody.",
            &[Heal(12)]
        )]
    }
}

impl StoryId {
    pub fn def(self) -> &'static StoryDef {
        &STORIES[self as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ends_of_every_answer_add_up() {
        for story in STORIES {
            assert!(story.answers.len() >= 2, "{} is no decision", story.title);
            for answer in story.answers {
                let sum: u32 = answer.ends.iter().map(|end| end.chance).sum();
                assert_eq!(sum, 100, "{}: {}", story.title, answer.label);
                for end in answer.ends {
                    let asks = |fate: &Fate| matches!(fate, Spice | Remove(_) | Copy | Fight);
                    let early = end.does.iter().rev().skip(1).any(asks);
                    assert!(!early, "{}: {} asks too early", story.title, answer.label);
                }
            }
        }
    }

    #[test]
    fn everybody_can_afford_one_answer() {
        for story in STORIES {
            assert!(story.answers.iter().any(|answer| answer.price() == 0), "{}", story.title);
        }
    }
}
