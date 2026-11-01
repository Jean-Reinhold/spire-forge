//! Card, relic, character and keyword data, loaded from `data/*.json`.

use std::collections::{HashMap, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::text::KeywordIndex;

/// Declares a closed set of values with a stable slug (used in JSON and URLs)
/// and a display label.
macro_rules! labeled_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => ($slug:literal, $label:literal)),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum $name {
            $(#[serde(rename = $slug)] $variant),+
        }

        #[allow(dead_code)] // shared accessors; not every enum uses all of them
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn slug(self) -> &'static str {
                match self { $($name::$variant => $slug),+ }
            }

            pub fn label(self) -> &'static str {
                match self { $($name::$variant => $label),+ }
            }
        }
    };
}

labeled_enum!(
    /// Card pool a card belongs to. Declaration order is the library order.
    Character {
        Ironclad => ("ironclad", "Ironclad"),
        Silent => ("silent", "Silent"),
        Defect => ("defect", "Defect"),
        Watcher => ("watcher", "Watcher"),
        Colorless => ("colorless", "Colorless"),
        Curse => ("curse", "Curse"),
    }
);

labeled_enum!(CardType {
    Attack => ("attack", "Attack"),
    Skill => ("skill", "Skill"),
    Power => ("power", "Power"),
    Status => ("status", "Status"),
    Curse => ("curse", "Curse"),
});

labeled_enum!(Rarity {
    Basic => ("basic", "Basic"),
    Common => ("common", "Common"),
    Uncommon => ("uncommon", "Uncommon"),
    Rare => ("rare", "Rare"),
    Special => ("special", "Special"),
    Curse => ("curse", "Curse"),
});

labeled_enum!(Target {
    Enemy => ("enemy", "Enemy"),
    AllEnemies => ("all_enemies", "All enemies"),
    SelfOnly => ("self", "Self"),
    SelfAndEnemy => ("self_and_enemy", "Self and enemy"),
    All => ("all", "Everyone"),
    None => ("none", "None"),
});

labeled_enum!(RelicTier {
    Starter => ("starter", "Starter"),
    Common => ("common", "Common"),
    Uncommon => ("uncommon", "Uncommon"),
    Rare => ("rare", "Rare"),
    Boss => ("boss", "Boss"),
    Shop => ("shop", "Shop"),
    Special => ("special", "Special"),
});

/// Energy cost. JSON: a number, `"x"`, or `"unplayable"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Cost {
    Energy(u8),
    Special(SpecialCost),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpecialCost {
    X,
    Unplayable,
}

impl Cost {
    /// Text shown in the cost orb; `None` for unplayable cards, which have no orb.
    pub fn orb_label(self) -> Option<String> {
        match self {
            Cost::Energy(n) => Some(n.to_string()),
            Cost::Special(SpecialCost::X) => Some("X".to_owned()),
            Cost::Special(SpecialCost::Unplayable) => None,
        }
    }

    /// Filter bucket slug: `0`, `1`, `2`, `3+`, `x` or `unplayable`.
    pub fn bucket(self) -> &'static str {
        match self {
            Cost::Energy(0) => "0",
            Cost::Energy(1) => "1",
            Cost::Energy(2) => "2",
            Cost::Energy(_) => "3+",
            Cost::Special(SpecialCost::X) => "x",
            Cost::Special(SpecialCost::Unplayable) => "unplayable",
        }
    }
}

impl fmt::Display for Cost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.orb_label().unwrap_or_else(|| "Unplayable".to_owned()))
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub id: String,
    pub name: String,
    pub character: Character,
    #[serde(rename = "type")]
    pub kind: CardType,
    pub rarity: Rarity,
    pub cost: Cost,
    pub target: Target,
    /// Card text. `\n` breaks lines; `[R]` `[G]` `[B]` `[W]` `[E]` draw energy icons.
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damage: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magic_number: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hit_count: Option<i32>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub exhaust: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub ethereal: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub innate: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub retain: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Absent for cards that cannot be upgraded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<Upgrade>,
}

/// What changes when a card is upgraded. Stat fields are deltas; `cost` is the new cost.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Upgrade {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<Cost>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damage: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magic_number: Option<i32>,
    pub description: String,
}

impl Card {
    /// Cost, name suffix and text of the card face, base or upgraded.
    /// Cards without an upgrade show their base face either way.
    pub fn face(&self, upgraded: bool) -> Face<'_> {
        match (&self.upgrade, upgraded) {
            (Some(up), true) => Face {
                cost: up.cost.unwrap_or(self.cost),
                description: &up.description,
                upgraded: true,
            },
            _ => Face {
                cost: self.cost,
                description: &self.description,
                upgraded: false,
            },
        }
    }
}

pub struct Face<'a> {
    pub cost: Cost,
    pub description: &'a str,
    pub upgraded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relic {
    pub id: String,
    pub name: String,
    pub tier: RelicTier,
    /// Set for relics only one character can find; absent for shared relics.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<Character>,
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flavor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayableCharacter {
    pub id: Character,
    pub name: String,
    pub hp: u32,
    pub energy: u32,
    pub starting_relic: String,
    /// Card ids, one entry per copy.
    pub starting_deck: Vec<String>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keyword {
    pub id: String,
    /// Spellings highlighted in card and relic text, e.g. `exhaust`, `exhausted`.
    pub names: Vec<String>,
    pub description: String,
}

pub struct Catalog {
    /// Sorted by character, rarity, then name.
    pub cards: Vec<Card>,
    /// Sorted by tier, then name.
    pub relics: Vec<Relic>,
    pub characters: Vec<PlayableCharacter>,
    pub keywords: Vec<Keyword>,
    pub keyword_index: KeywordIndex,
    card_by_id: HashMap<String, usize>,
    relic_by_id: HashMap<String, usize>,
}

impl Catalog {
    /// Data compiled into the binary from `data/`.
    pub fn embedded() -> Result<Self, String> {
        Self::from_json(
            include_str!("../data/cards.json"),
            include_str!("../data/relics.json"),
            include_str!("../data/characters.json"),
            include_str!("../data/keywords.json"),
        )
    }

    pub fn from_json(
        cards: &str,
        relics: &str,
        characters: &str,
        keywords: &str,
    ) -> Result<Self, String> {
        let mut cards: Vec<Card> = parse("cards.json", cards)?;
        let mut relics: Vec<Relic> = parse("relics.json", relics)?;
        let characters: Vec<PlayableCharacter> = parse("characters.json", characters)?;
        let keywords: Vec<Keyword> = parse("keywords.json", keywords)?;

        cards.sort_by(|a, b| {
            (a.character, a.rarity, &a.name, &a.id).cmp(&(b.character, b.rarity, &b.name, &b.id))
        });
        relics.sort_by(|a, b| (a.tier, &a.name).cmp(&(b.tier, &b.name)));

        let card_by_id = index("cards.json", cards.iter().map(|c| c.id.as_str()))?;
        let relic_by_id = index("relics.json", relics.iter().map(|r| r.id.as_str()))?;

        for relic in &relics {
            if matches!(
                relic.character,
                Some(Character::Colorless | Character::Curse)
            ) {
                return Err(format!(
                    "relics.json: relic {} has character {:?}; use a playable character or omit it",
                    relic.id, relic.character
                ));
            }
        }

        let mut seen = HashSet::new();
        for hero in &characters {
            if !seen.insert(hero.id) {
                return Err(format!(
                    "characters.json: duplicate character {}",
                    hero.id.slug()
                ));
            }
            if !relic_by_id.contains_key(&hero.starting_relic) {
                return Err(format!(
                    "characters.json: {} starts with unknown relic {}",
                    hero.name, hero.starting_relic
                ));
            }
            if let Some(missing) = hero
                .starting_deck
                .iter()
                .find(|id| !card_by_id.contains_key(*id))
            {
                return Err(format!(
                    "characters.json: {} starts with unknown card {missing}",
                    hero.name
                ));
            }
        }

        let keyword_index = KeywordIndex::new(&keywords);
        Ok(Catalog {
            cards,
            relics,
            characters,
            keywords,
            keyword_index,
            card_by_id,
            relic_by_id,
        })
    }

    pub fn card(&self, id: &str) -> Option<&Card> {
        self.card_by_id.get(id).map(|&i| &self.cards[i])
    }

    pub fn relic(&self, id: &str) -> Option<&Relic> {
        self.relic_by_id.get(id).map(|&i| &self.relics[i])
    }

    pub fn keyword(&self, id: &str) -> Option<&Keyword> {
        self.keywords.iter().find(|k| k.id == id)
    }

    /// Characters whose starting relic is `relic_id`.
    pub fn starters_of(&self, relic_id: &str) -> impl Iterator<Item = &PlayableCharacter> {
        self.characters
            .iter()
            .filter(move |c| c.starting_relic == relic_id)
    }
}

fn parse<T: serde::de::DeserializeOwned>(file: &str, json: &str) -> Result<T, String> {
    serde_json::from_str(json).map_err(|e| format!("{file}: {e}"))
}

fn index<'a>(
    file: &str,
    ids: impl Iterator<Item = &'a str>,
) -> Result<HashMap<String, usize>, String> {
    let mut map = HashMap::new();
    for (i, id) in ids.enumerate() {
        if map.insert(id.to_owned(), i).is_some() {
            return Err(format!("{file}: duplicate id {id}"));
        }
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHARACTERS: &str = r#"[{"id":"ironclad","name":"Ironclad","hp":80,"energy":3,
        "starting_relic":"BURNING_BLOOD","starting_deck":["STRIKE_R"],"description":""}]"#;
    const RELICS: &str = r#"[{"id":"BURNING_BLOOD","name":"Burning Blood","tier":"starter",
        "character":"ironclad","description":"At the end of combat, heal 6 HP."}]"#;
    const STRIKE: &str = r#"{"id":"STRIKE_R","name":"Strike","character":"ironclad","type":"attack",
        "rarity":"basic","cost":1,"target":"enemy","description":"Deal 6 damage."}"#;

    #[test]
    fn shipped_data_passes_validation() {
        let catalog = Catalog::embedded().expect("data/ is valid");
        for hero in &catalog.characters {
            assert!(catalog.relic(&hero.starting_relic).is_some());
        }
    }

    #[test]
    fn rejects_starting_deck_with_unknown_card() {
        let err = Catalog::from_json("[]", RELICS, CHARACTERS, "[]")
            .err()
            .unwrap();
        assert!(err.contains("unknown card STRIKE_R"), "{err}");
    }

    #[test]
    fn rejects_duplicate_card_ids() {
        let cards = format!("[{STRIKE},{STRIKE}]");
        let err = Catalog::from_json(&cards, RELICS, CHARACTERS, "[]")
            .err()
            .unwrap();
        assert!(err.contains("duplicate id STRIKE_R"), "{err}");
    }

    #[test]
    fn rejects_misspelled_fields() {
        let cards = format!("[{}]", STRIKE.replace("\"target\"", "\"targt\""));
        let err = Catalog::from_json(&cards, RELICS, CHARACTERS, "[]")
            .err()
            .unwrap();
        assert!(err.contains("targt"), "{err}");
    }

    #[test]
    fn cost_accepts_numbers_x_and_unplayable() {
        let costs: Vec<Cost> = serde_json::from_str(r#"[0, 3, "x", "unplayable"]"#).unwrap();
        let labels: Vec<_> = costs.iter().map(|c| c.orb_label()).collect();
        assert_eq!(
            labels,
            [Some("0".into()), Some("3".into()), Some("X".into()), None]
        );
    }
}
