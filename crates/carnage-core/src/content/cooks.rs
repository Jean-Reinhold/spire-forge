//! The four cooks.

use serde::{Deserialize, Serialize};

use super::cards::CardId as C;
use super::tools::ToolId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CookId {
    Berta,
    Moss,
    Luc,
    Olli,
}

pub struct CookDef {
    pub name: &'static str,
    pub trade: &'static str,
    pub about: &'static str,
    /// How the cook fights, for the page where the player chooses one.
    pub style: &'static str,
    pub health: i32,
    pub tool: ToolId,
    pub deck: &'static [(C, usize)],
}

static BERTA: CookDef = CookDef {
    name: "Berta",
    trade: "The Butcher",
    about: "Forty years behind the counter. Never washes her apron.",
    style: "Sharpens her knife and decides whether one big cut or many small ones are better.",
    health: 70,
    tool: ToolId::LeatherBelt,
    deck: &[(C::KitchenKnife, 4), (C::PotLid, 4), (C::Whetstone, 1), (C::SundayRoast, 1)],
};

static MOSS: CookDef = CookDef {
    name: "Moss",
    trade: "The Forager",
    about: "Goes out before dawn and comes back with something.",
    style: "Finds small free cards. Some of them are mushrooms, and nobody knows them yet.",
    health: 66,
    tool: ToolId::Rucksack,
    deck: &[(C::WalkingStick, 4), (C::ThickCoat, 4), (C::Basket, 1), (C::MushroomSoup, 1)],
};

static LUC: CookDef = CookDef {
    name: "Luc",
    trade: "The Pastry Chef",
    about: "Cries at weddings. Only because of the cake.",
    style: "Builds a cake. The higher a layer sits, the more it does. A bite knocks one off.",
    health: 66,
    tool: ToolId::CakeBoard,
    deck: &[(C::RollingPin, 4), (C::FlourCloud, 4), (C::SpongeCake, 1), (C::CutTheCake, 1)],
};

static OLLI: CookDef = CookDef {
    name: "Olli",
    trade: "The Dishwasher",
    about: "Not a cook. Has seen what comes back from the tables.",
    style: "Piles up plates to throw or wash them. At ten plates the pile falls on everybody.",
    health: 72,
    tool: ToolId::RubberDuck,
    deck: &[(C::WetTowel, 4), (C::RubberGloves, 4), (C::StackUp, 1), (C::Frisbee, 1)],
};

impl CookId {
    pub const ALL: [Self; 4] = [Self::Berta, Self::Moss, Self::Luc, Self::Olli];

    pub fn def(self) -> &'static CookDef {
        match self {
            Self::Berta => &BERTA,
            Self::Moss => &MOSS,
            Self::Luc => &LUC,
            Self::Olli => &OLLI,
        }
    }
}
