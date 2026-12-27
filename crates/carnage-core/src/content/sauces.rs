//! Sauces. They work once, cost no Heat, and use the same effects as cards.

use serde::{Deserialize, Serialize};

use super::cards::{Do, N, Pile, Rarity, To};
use super::status::Status as S;

pub struct SauceDef {
    pub name: &'static str,
    pub rarity: Rarity,
    pub does: &'static [Do],
    pub line: &'static str,
}

macro_rules! sauces {
    ($( $id:ident $name:literal $rarity:ident [$($does:expr),*] $line:literal )*) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        pub enum SauceId { $( $id ),* }

        static SAUCES: &[SauceDef] = &[ $( SauceDef {
            name: $name,
            rarity: Rarity::$rarity,
            does: &[ $( $does ),* ],
            line: $line,
        } ),* ];

        impl SauceId {
            pub const ALL: &[Self] = &[ $( Self::$id ),* ];
        }
    };
}

const fn is(value: i32) -> N {
    N::Is(value)
}

sauces! {
    HotSauce "Hot Sauce" Common [Do::Hit(To::All, is(12))]
        "The label is a warning."
    Gravy "Gravy" Common [Do::Heal(is(14))]
        "Fixes most things."
    Ketchup "Ketchup" Common [Do::Block(is(16))]
        "Nothing for a long time, and then all of it."
    Mustard "Mustard" Common [Do::Gain(S::Edge, is(7))]
        "Goes straight to the nose."
    Honey "Honey" Common [Do::Feed(To::Target, is(14))]
        "Three thousand years old and still fine."
    Vinaigrette "Vinaigrette" Common [Do::Give(To::Target, S::Salted, is(6))]
        "Shake well. It holds a grudge."
    SoySauce "Soy Sauce" Common [Do::Draw(is(3))]
        "From the drawer with the little packets."
    DoubleEspresso "Double Espresso" Common [Do::Heat(is(3))]
        "Not a sauce. Nobody dared to say so."
    Bechamel "Béchamel" Uncommon [Do::FinishAll]
        "The only one that comes out right when you stop looking."
    Pesto "Pesto" Uncommon [Do::Take(Pile::Discard, is(2))]
        "You find it in the back of the fridge, and you remember."
    Toffee "Toffee" Uncommon [Do::Give(To::Target, S::Stuck, is(1))]
        "Talk to it later."
    LemonJuice "Lemon Juice" Uncommon [Do::Cleanse, Do::Gain(S::Lid, is(1))]
        "Cuts through everything."
    ChiliOil "Chili Oil" Uncommon [Do::Give(To::All, S::Burning, is(10))]
        "Red is not only a colour."
    ChickenStock "Chicken Stock" Rare [Do::Gain(S::Warm, is(6))]
        "The answer to a question that nobody asked."
    HouseSauce "House Sauce" Rare [Do::Gain(S::Anger, is(3))]
        "The recipe left with the chef."
}

impl SauceId {
    pub fn def(self) -> &'static SauceDef {
        &SAUCES[self as usize]
    }

    /// The health from a sauce that does nothing but heal. It also works outside of a fight.
    pub fn heals(self) -> Option<i32> {
        match self.def().does {
            [Do::Heal(N::Is(health))] => Some(*health),
            _ => None,
        }
    }

    /// The player has to choose a guest for it.
    pub fn aims(self) -> bool {
        self.def().does.iter().any(Do::aims)
    }
}
