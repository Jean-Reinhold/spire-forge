//! Query-string filters shared by the HTML pages and the JSON API.
//! Every field is a slug; an empty field means "any". Unknown slugs match nothing.

use serde::Deserialize;

use crate::catalog::{Card, Relic};

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct CardQuery {
    pub character: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub rarity: String,
    /// `0`, `1`, `2`, `3+`, `x` or `unplayable`.
    pub cost: String,
    /// Case-insensitive search over name and text.
    pub q: String,
    /// `1` shows upgraded faces.
    pub upgraded: String,
}

impl CardQuery {
    pub fn upgraded(&self) -> bool {
        matches!(self.upgraded.as_str(), "1" | "on" | "true")
    }

    pub fn matches(&self, card: &Card) -> bool {
        let needle = self.q.trim().to_lowercase();
        (self.character.is_empty() || card.character.slug() == self.character)
            && (self.kind.is_empty() || card.kind.slug() == self.kind)
            && (self.rarity.is_empty() || card.rarity.slug() == self.rarity)
            && (self.cost.is_empty() || card.face(self.upgraded()).cost.bucket() == self.cost)
            && (needle.is_empty()
                || card.name.to_lowercase().contains(&needle)
                || card
                    .face(self.upgraded())
                    .description
                    .to_lowercase()
                    .contains(&needle))
    }

    /// `/cards` URL with the same filters but a different character tab.
    pub fn href_for_character(&self, character: &str) -> String {
        let mut other = self.clone();
        other.character = character.to_owned();
        href(
            "/cards",
            &[
                ("character", &other.character),
                ("type", &other.kind),
                ("rarity", &other.rarity),
                ("cost", &other.cost),
                ("q", &other.q),
                ("upgraded", &other.upgraded),
            ],
        )
    }
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct RelicQuery {
    pub tier: String,
    /// A character slug, or `shared` for relics every character can find.
    pub character: String,
    pub q: String,
}

impl RelicQuery {
    pub fn matches(&self, relic: &Relic) -> bool {
        let needle = self.q.trim().to_lowercase();
        let character = match relic.character {
            Some(c) => c.slug(),
            None => "shared",
        };
        (self.tier.is_empty() || relic.tier.slug() == self.tier)
            && (self.character.is_empty() || character == self.character)
            && (needle.is_empty()
                || relic.name.to_lowercase().contains(&needle)
                || relic.description.to_lowercase().contains(&needle))
    }
}

fn href(path: &str, params: &[(&str, &str)]) -> String {
    let pairs: Vec<String> = params
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| format!("{k}={}", encode(v)))
        .collect();
    if pairs.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?{}", pairs.join("&"))
    }
}

fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
