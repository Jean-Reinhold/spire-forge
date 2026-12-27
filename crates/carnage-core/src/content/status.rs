//! Everything that sticks to a cook or a guest for a while.
//!
//! There are three groups: the words of the rules, the habits of the cooks, and the
//! peculiarities of the guests. All of them are a name, a sentence and a number.

use serde::{Deserialize, Serialize};

pub struct StatusDef {
    pub name: &'static str,
    /// `{}` is the number.
    pub text: &'static str,
    /// Bad for whoever has it.
    pub bad: bool,
}

macro_rules! statuses {
    ($( $id:ident $name:literal $mood:ident $text:literal )*) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        pub enum Status { $( $id ),* }

        static STATUSES: &[StatusDef] = &[ $( StatusDef {
            name: $name,
            text: $text,
            bad: statuses!(@ $mood),
        } ),* ];

        impl Status {
            pub const ALL: &[Self] = &[ $( Self::$id ),* ];
        }
    };
    (@ good) => { false };
    (@ bad) => { true };
}

statuses! {
    // The words of the rules
    Edge "Edge" good "The next hit deals {} more damage. Every hit takes 1 away."
    Anger "Anger" good "Every hit deals {} more damage."
    Burning "Burning" bad "Loses {} health at the end of the turn. Then half of the fire goes out."
    Salted "Salted" bad "The next {} hits deal 3 more damage each."
    Limp "Limp" bad "The next {} hits deal half the damage."
    Stuck "Stuck" bad "Does nothing for {} turns. The plan waits."
    Lid "Lid" good "The next {} hits do nothing."
    Crust "Crust" good "Gets {} Block at the end of the turn."
    Warm "Warm" good "Heals {} health at the end of the turn. Then there is 1 less."
    Chilled "Chilled" bad "{} less Heat next turn."
    Tangled "Tangled" bad "The next {} cards cost 1 more."
    Foam "Foam" good "Up to {} of your Block stay when your turn starts."

    // Berta
    MorningHone "Morning Hone" good "You get {} Edge at the start of your turn."
    CounterService "Counter Service" good "A guest that hits you takes {} damage."
    GoodKnife "The Good Knife" good "The first {} hits of every turn take no Edge away."
    FortyYears "Forty Years" good "Whenever you get Edge, you get {} more."

    // Moss
    SharpEyes "Sharp Eyes" good "You forage {} at the start of your turn."
    NettleHedge "Nettle Hedge" good "A guest that hits you gets {} Burning."
    Squirrel "Squirrel" good "Whenever you use a find, a random guest takes {} damage."
    OldForest "Old Forest" good "The numbers of your finds are {} higher."

    // Luc
    SteadyHands "Steady Hands" good "The cake does not lose layers."
    CakeStand "Cake Stand" good "The cake loses no layers until your next turn."
    Proofing "Proofing" good "At the start of your turn, the cake gets {} layers of Sponge."
    Perfectionist "Perfectionist" good "Every layer counts {} more."
    SweetTooth "Sweet Tooth" good "Whenever you feed a guest, you get {} Block."

    // Olli
    DishRack "Dish Rack" good "The pile holds {} more plates."
    RinseCycle "Rinse Cycle" good "At the end of your turn, you wash up to {} plates. 4 Block for each."
    Clatter "Clatter" good "Whenever you get a plate, a random guest takes {} damage."
    LongShift "Long Shift" good "Whenever you serve a dish, you get {} more plates."
    Unbreakable "Unbreakable" good "When the pile falls, it does not fall on you."
    ConveyorBelt "Conveyor Belt" good "Whenever you play a card, you get {} plates."

    // For everybody
    LongArms "Long Arms" good "You draw until you hold {} more cards."
    LowFlame "Low Flame" good "Dishes need {} turns longer to burn."
    HouseSpecial "House Special" good "Whenever you serve a dish that is done, you draw {} cards."
    SlowCooker "Slow Cooker" good "At the end of your turn, every dish on the stove gives {} Block."

    // Guests
    Wobbles "Wobbles" good "One hit takes {} health at most."
    Shell "Shell" good "A hit below {} damage deals only 1."
    Twins "Close Friends" good "Gets {} Anger when another guest leaves."
    ManyEyes "Many Eyes" good "Its hits deal {} more damage while a dish is on your stove."
    Tears "Tears" good "When its Block breaks, you get {} Limp."
    Steam "Steam" good "You cannot see its second sign."
    LightAsAir "Light as Air" bad "A hit of {} or more makes it fall together. It loses half of its health."
    Firm "Firm" good "Its Block stays."
    ShutTight "Shut Tight" good "It is closed. Damage and food do nothing."
    IsSet "Set" good "When you play an attack, it snaps and deals {} damage to you."
    Rises "Rises" good "Gets {} health at the end of its turn, and its maximum goes up."
    HotGrease "Hot Grease" good "Gets {} Anger whenever you stoke the fire."
    Candles "Candles" good "Hits once for every candle. Every hit that hurts puts one of {} out."
    Ferments "Ferments" good "Gets {} Anger at the end of its turn. 15 damage or 8 food in one turn let the pressure out."
    Collects "Collects" good "There are {} things in the pot. A hit of 10 or more knocks one out."
    Frost "Frost" good "Your burners are cold as long as it is angry about the light."
    DoubleShot "Double Shot" good "Moves twice in every second turn."
    FineTaste "Fine Taste" good "A dish that is done counts double. Any other dish gives it {} Anger."
    Tiers "Tiers" good "It has {} tiers. When one falls, the next one wakes up."
    Devours "Devours" good "At the end of its turn, it burns the top {} cards of your draw pile. They feed it."
    Nervous "Nervous" bad "Breaks in {} turns and deals 18 damage to you."
}

impl Status {
    pub fn def(self) -> &'static StatusDef {
        &STATUSES[self as usize]
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    pub fn text(self, amount: i32) -> String {
        self.def().text.replace("{}", &amount.to_string())
    }

    /// The words that cards and pages explain and show in gold.
    pub fn is_word(self) -> bool {
        self <= Self::Foam
    }
}
