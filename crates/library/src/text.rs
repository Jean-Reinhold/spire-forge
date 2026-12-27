//! Renders card and relic text the way the game prints it: gold keywords,
//! energy icons, and green numbers on upgraded cards.

use std::collections::HashMap;
use std::sync::LazyLock;

use maud::{Markup, html};
use regex::Regex;

use crate::catalog::{Character, Keyword};

static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b\d+\b").unwrap());

/// Energy icon colour. `[E]` in text takes the colour of the card's character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Energy {
    Red,
    Green,
    Blue,
    Purple,
    Colorless,
}

impl Energy {
    pub fn of(character: Character) -> Self {
        match character {
            Character::Ironclad => Energy::Red,
            Character::Silent => Energy::Green,
            Character::Defect => Energy::Blue,
            Character::Watcher => Energy::Purple,
            Character::Colorless | Character::Curse => Energy::Colorless,
        }
    }

    fn class(self) -> &'static str {
        match self {
            Energy::Red => "energy energy--red",
            Energy::Green => "energy energy--green",
            Energy::Blue => "energy energy--blue",
            Energy::Purple => "energy energy--purple",
            Energy::Colorless => "energy energy--colorless",
        }
    }
}

/// Finds keyword spellings, energy tokens, numbers and line breaks in one pass.
pub struct KeywordIndex {
    tokens: Regex,
    id_by_name: HashMap<String, String>,
}

impl KeywordIndex {
    pub fn new(keywords: &[Keyword]) -> Self {
        let mut id_by_name = HashMap::new();
        for keyword in keywords {
            for name in &keyword.names {
                // `dark+` and `dark` are the same keyword; the pattern allows a trailing `+`.
                let name = name.trim_end_matches('+').to_lowercase();
                id_by_name.entry(name).or_insert_with(|| keyword.id.clone());
            }
        }
        let mut names: Vec<&str> = id_by_name.keys().map(String::as_str).collect();
        // Longest first, so `lightning` wins over a shorter overlapping name.
        names.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
        let keyword_alt = if names.is_empty() {
            r"[^\s\S]".to_owned()
        } else {
            let alts: Vec<String> = names.iter().map(|n| regex::escape(n)).collect();
            format!(r"\b(?:{})\b\+?", alts.join("|"))
        };
        let tokens = Regex::new(&format!(
            r"(?i)(?P<energy>\[[RGBWE]\])|(?P<br>\n)|(?P<num>\b\d+\b)|(?P<kw>{keyword_alt})"
        ))
        .expect("keyword pattern compiles");
        KeywordIndex { tokens, id_by_name }
    }

    /// Ids of keywords mentioned in `text`, in order of first mention.
    pub fn mentioned(&self, text: &str) -> Vec<&str> {
        let mut ids: Vec<&str> = Vec::new();
        for caps in self.tokens.captures_iter(text) {
            if let Some(m) = caps.name("kw")
                && let Some(id) = self
                    .id_by_name
                    .get(&m.as_str().trim_end_matches('+').to_lowercase())
                && !ids.contains(&id.as_str())
            {
                ids.push(id);
            }
        }
        ids
    }

    fn segments<'t>(
        &self,
        text: &'t str,
        energy: Energy,
        baseline: Option<&str>,
    ) -> Vec<Segment<'t>> {
        let changed = baseline
            .map(|b| changed_numbers(b, text))
            .unwrap_or_default();
        let mut out = Vec::new();
        let mut last = 0;
        let mut number = 0;
        for caps in self.tokens.captures_iter(text) {
            let whole = caps.get(0).unwrap();
            if whole.start() > last {
                out.push(Segment::Text(&text[last..whole.start()]));
            }
            last = whole.end();
            if let Some(m) = caps.name("energy") {
                out.push(Segment::Energy(match &m.as_str()[1..2] {
                    "R" | "r" => Energy::Red,
                    "G" | "g" => Energy::Green,
                    "B" | "b" => Energy::Blue,
                    "W" | "w" => Energy::Purple,
                    _ => energy,
                }));
            } else if caps.name("br").is_some() {
                out.push(Segment::Break);
            } else if let Some(m) = caps.name("num") {
                out.push(Segment::Number(
                    m.as_str(),
                    changed.get(number).copied().unwrap_or(false),
                ));
                number += 1;
            } else {
                out.push(Segment::Keyword(whole.as_str()));
            }
        }
        if last < text.len() {
            out.push(Segment::Text(&text[last..]));
        }
        out
    }

    /// Card or relic text as HTML. With `baseline` (the un-upgraded text), numbers
    /// that differ from the baseline are marked as upgraded.
    pub fn render(&self, text: &str, energy: Energy, baseline: Option<&str>) -> Markup {
        html! {
            @for segment in self.segments(text, energy, baseline) {
                @match segment {
                    Segment::Text(t) => (t),
                    Segment::Break => br;
                    Segment::Energy(e) => span class=(e.class()) role="img" aria-label="Energy" {},
                    Segment::Number(n, true) => span.num.num--up { (n) },
                    Segment::Number(n, false) => (n),
                    Segment::Keyword(k) => span.kw { (k) },
                }
            }
        }
    }
}

#[derive(Debug, PartialEq)]
enum Segment<'t> {
    Text(&'t str),
    Break,
    Energy(Energy),
    Number(&'t str, bool),
    Keyword(&'t str),
}

/// Marks each number in `upgraded` that differs from the number at the same position
/// in `base`. If the texts have different numbers of values, nothing is marked.
fn changed_numbers(base: &str, upgraded: &str) -> Vec<bool> {
    let before: Vec<&str> = NUMBER.find_iter(base).map(|m| m.as_str()).collect();
    let after: Vec<&str> = NUMBER.find_iter(upgraded).map(|m| m.as_str()).collect();
    if before.len() != after.len() {
        return vec![false; after.len()];
    }
    before.iter().zip(&after).map(|(b, a)| b != a).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> KeywordIndex {
        let kw = |id: &str, names: &[&str]| Keyword {
            id: id.into(),
            names: names.iter().map(|n| n.to_string()).collect(),
            description: String::new(),
        };
        KeywordIndex::new(&[
            kw("block", &["block", "blocks"]),
            kw("dark", &["dark", "dark+"]),
            kw("exhaust", &["exhaust", "exhausted"]),
        ])
    }

    #[test]
    fn marks_only_numbers_that_changed_on_upgrade() {
        let base = "Gain 2 Strength.\nAt the end of this turn, lose 2 Strength.";
        let up = "Gain 4 Strength.\nAt the end of this turn, lose 4 Strength.";
        let marks: Vec<bool> = index()
            .segments(up, Energy::Red, Some(base))
            .into_iter()
            .filter_map(|s| match s {
                Segment::Number(_, changed) => Some(changed),
                _ => None,
            })
            .collect();
        assert_eq!(marks, [true, true]);

        assert_eq!(
            changed_numbers("Deal 8 damage. Apply 2.", "Deal 10 damage. Apply 2."),
            [true, false]
        );
    }

    #[test]
    fn keywords_match_whole_words_and_plus_variants() {
        let idx = index();
        let segs = idx.segments(
            "Channel 1 Dark+. Unblocked damage is Exhausted.",
            Energy::Blue,
            None,
        );
        let keywords: Vec<&str> = segs
            .iter()
            .filter_map(|s| match s {
                Segment::Keyword(k) => Some(*k),
                _ => None,
            })
            .collect();
        assert_eq!(keywords, ["Dark+", "Exhausted"]);
        assert_eq!(
            idx.mentioned("Exhaust. Gain 5 Block. Exhaust."),
            ["exhaust", "block"]
        );
    }

    #[test]
    fn generic_energy_takes_the_card_colour() {
        let segs = index().segments("Gain [E] [R].", Energy::Purple, None);
        assert!(segs.contains(&Segment::Energy(Energy::Purple)));
        assert!(segs.contains(&Segment::Energy(Energy::Red)));
    }
}
