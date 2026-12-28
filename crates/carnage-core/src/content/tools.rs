//! Tools. They work by themselves for the rest of the run.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tier {
    /// A cook brings it along.
    Own,
    Common,
    Uncommon,
    Rare,
    /// Left behind by a boss. Every one of them has a price.
    Signature,
}

pub struct ToolDef {
    pub name: &'static str,
    pub tier: Tier,
    pub text: &'static str,
    /// One dry line about the thing itself.
    pub line: &'static str,
}

macro_rules! tools {
    ($( $id:ident $name:literal $tier:ident $text:literal $line:literal )*) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        pub enum ToolId { $( $id ),* }

        static TOOLS: &[ToolDef] = &[ $( ToolDef {
            name: $name,
            tier: Tier::$tier,
            text: $text,
            line: $line,
        } ),* ];

        impl ToolId {
            pub const ALL: &[Self] = &[ $( Self::$id ),* ];
        }
    };
}

tools! {
    // What the cooks bring along
    LeatherBelt "Leather Belt" Own
        "You start every fight with 2 Edge."
        "It has held up more than trousers."
    Rucksack "Rucksack" Own
        "You start every fight with a find."
        "Something in it is still growing."
    CakeBoard "Cake Board" Own
        "You start every fight with a layer of Sponge."
        "Round, golden, and made of cardboard."
    RubberDuck "Rubber Duck" Own
        "You start every fight with 8 Foam."
        "It knows what is under the water."

    // Common
    TeaTowel "Tea Towel" Common
        "You start every fight with 7 Block."
        "A souvenir from a place that closed."
    Matchbox "Matchbox" Common
        "You have 1 more Heat in the first turn of every fight."
        "Three left. There are always three left."
    SaltShaker "Salt Shaker" Common
        "Every guest starts a fight with 2 Salted."
        "With a few grains of rice in it."
    FirePoker "Fire Poker" Common
        "When you stoke the fire, you get 4 Block."
        "Warm on one end and useful on both."
    BreadBasket "Bread Basket" Common
        "When a guest leaves full, you heal 3 health."
        "Nobody ever asks for the second one."
    TipJar "Tip Jar" Common
        "You get 8 more coins after every fight."
        "The first coin was glued in to get things going."
    PaperHat "Paper Hat" Common
        "Your maximum health goes up by 8."
        "Nobody looks good in it. That helps."
    LoyaltyCard "Loyalty Card" Common
        "Everything in Crumb's corner costs a quarter less."
        "Nine stamps out of ten."
    OvenGlove "Oven Glove" Common
        "The first bite of every fight takes 6 less."
        "Shaped like a crocodile."
    DessertSpoon "Dessert Spoon" Common
        "When you eat after a fight, you heal 4 more health."
        "There is always room."
    CorkBoard "Cork Board" Common
        "You draw 2 more cards in the first turn of every fight."
        "The plan for a week that never came."
    FridgeMagnet "Fridge Magnet" Common
        "Attacks that cost 0 deal 3 more damage."
        "It says HO ID YS now."
    PepperMill "Pepper Mill" Common
        "When you serve a burnt dish, every guest gets 3 Burning."
        "As long as an arm. The waiter insists."

    // Uncommon
    Trivet "Trivet" Uncommon
        "You have 1 more burner."
        "Three legs, no opinions."
    Bellows "Bellows" Uncommon
        "You can stoke the fire twice in every turn."
        "It sighs when nobody uses it."
    Thermometer "Thermometer" Uncommon
        "Your dishes need 1 turn longer to burn."
        "Goes up to eleven."
    RecipeBox "Recipe Box" Uncommon
        "The first dish of every fight costs 0."
        "Grandmother wrote: you will know when it is enough."
    DinnerBell "Dinner Bell" Uncommon
        "When a guest leaves, you get 1 Heat and draw a card."
        "Somebody always comes."
    EggTimer "Egg Timer" Uncommon
        "In the third turn of every fight, everything on the stove is done."
        "Shaped like a chicken, which seems unkind."
    FireBlanket "Fire Blanket" Uncommon
        "When a dish burns, you get 7 Block."
        "Pull here. Do not wait."
    DoggyBag "Doggy Bag" Uncommon
        "The first dish that you serve done in a fight goes back into your hand."
        "There is no dog."
    ReadingGlasses "Reading Glasses" Uncommon
        "After a fight, you choose from 4 cards."
        "So that is what the menu says."
    ChiliString "Chili String" Uncommon
        "When you play a habit, every guest gets 4 Burning."
        "Decoration. Please do not touch your eyes."
    StepStool "Step Stool" Uncommon
        "When you end your turn with 3 cards or more in your hand, you get 6 Block."
        "For the good things on the upper shelf."
    BigLadle "Big Ladle" Uncommon
        "Everything that feeds a guest feeds it 1 more."
        "Nobody has seen the bottom of it."

    // Rare
    PilotLight "Pilot Light" Rare
        "When you serve a dish that is done, the next dish of this turn costs 0."
        "Small, blue, and awake since 1926."
    MasterKey "Master Key" Rare
        "The house deals four doors."
        "It opens everything. The house is not happy about it."
    SecondApron "Second Apron" Rare
        "You can carry 2 more sauces."
        "For when the first one has seen too much."
    CandleStub "Candle Stub" Rare
        "Once in a run, when you would fall, you rise with 25 health."
        "Still enough for one more course."
    CastIronPan "Cast-Iron Pan" Rare
        "The first attack of every turn deals 5 more damage."
        "Never washed. Never forgiven."
    SilverCloche "Silver Cloche" Rare
        "The first dish that you serve done in a fight works twice."
        "Under it is another one."
    WoolSocks "Wool Socks" Rare
        "You start every fight with 3 Warm."
        "Knitted by somebody who worried."
    OldCookbook "Old Cookbook" Rare
        "Cards that you take after a fight come with a spice."
        "The best pages stick together."

    // Signature
    BigStove "The Big Stove" Signature
        "You have 1 more Heat in every turn. You cannot stoke the fire."
        "It does not need your help."
    OpenKitchen "Open Kitchen" Signature
        "You have 1 more Heat in every turn. Guests start every fight with 1 Anger."
        "They can see everything now."
    LongTable "The Long Table" Signature
        "You have 2 more burners. You draw until you hold 4 cards."
        "Somebody has to walk all the way."
    ServingHatch "Serving Hatch" Signature
        "You draw until you hold 6 cards. You cannot rest at the small stove."
        "Things come through. Nothing goes back."
    GoldenFork "Golden Fork" Signature
        "You have 1 more Heat in every turn. You cannot eat after a fight."
        "Too good for the drawer."
    CashRegister "Cash Register" Signature
        "You have 1 more Heat in every turn. Guests leave no coins."
        "It opens only for the owner."
    OldChimney "Old Chimney" Signature
        "You have 1 more Heat in every turn. Every fight starts with 2 Soot in your draw pile."
        "A hundred years of dinners."
}

impl ToolId {
    pub fn def(self) -> &'static ToolDef {
        &TOOLS[self as usize]
    }

    pub fn of_tier(tier: Tier) -> impl Iterator<Item = Self> {
        Self::ALL.iter().copied().filter(move |tool| tool.def().tier == tier)
    }
}
