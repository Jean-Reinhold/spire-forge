//! HTML pages. Card and relic markup mirrors the in-game layout; `static/style.css` draws it.

use maud::{DOCTYPE, Markup, html};

use crate::catalog::{
    Card, CardType, Catalog, Character, PlayableCharacter, Rarity, Relic, RelicTier,
};
use crate::query::{CardQuery, RelicQuery};
use crate::text::Energy;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Cards,
    Relics,
    Characters,
}

const COST_BUCKETS: &[(&str, &str)] = &[
    ("0", "0"),
    ("1", "1"),
    ("2", "2"),
    ("3+", "3+"),
    ("x", "X"),
    ("unplayable", "Unplayable"),
];

fn layout(title: &str, section: Option<Section>, body: Markup) -> Markup {
    let nav = |target: Section, href: &str, label: &str| {
        html! { a href=(href) class=[(section == Some(target)).then_some("active")] { (label) } }
    };
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) " · Spire Forge" }
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Kreon:wght@400;700&display=swap";
                link rel="stylesheet" href="/static/style.css";
            }
            body {
                header.site-header {
                    a.brand href="/" { "Spire Forge" }
                    nav.site-nav {
                        (nav(Section::Cards, "/cards", "Cards"))
                        (nav(Section::Relics, "/relics", "Relics"))
                        (nav(Section::Characters, "/characters", "Characters"))
                    }
                }
                main { (body) }
                footer.site-footer {
                    "Unofficial fan project. Slay the Spire and its card, relic and character names and text belong to Mega Crit. No game art is included."
                }
            }
        }
    }
}

fn glyph(kind: CardType) -> &'static str {
    match kind {
        CardType::Attack => "⚔",
        CardType::Skill => "⛨",
        CardType::Power => "✺",
        CardType::Status => "☁",
        CardType::Curse => "☠",
    }
}

/// One card, drawn like the game's card frame.
pub fn card_face(cat: &Catalog, card: &Card, upgraded: bool) -> Markup {
    let face = card.face(upgraded);
    let classes = format!(
        "card card--{} card--{} rarity--{}{}",
        card.character.slug(),
        card.kind.slug(),
        card.rarity.slug(),
        if face.upgraded { " is-upgraded" } else { "" },
    );
    let baseline = face.upgraded.then_some(card.description.as_str());
    let cost_changed = face.upgraded && face.cost != card.cost;
    html! {
        a class=(classes) href={ "/cards/" (card.id) } {
            @if let Some(cost) = face.cost.orb_label() {
                span.card__cost.num--up[cost_changed] { (cost) }
            }
            span.card__banner { span.card__name { (card.name) @if face.upgraded { "+" } } }
            span.card__art { span.card__glyph aria-hidden="true" { (glyph(card.kind)) } }
            span.card__type { (card.kind.label()) }
            span.card__text {
                span.card__text-inner {
                    (cat.keyword_index.render(face.description, Energy::of(card.character), baseline))
                }
            }
        }
    }
}

pub fn cards_page(cat: &Catalog, query: &CardQuery) -> Markup {
    let cards: Vec<&Card> = cat.cards.iter().filter(|c| query.matches(c)).collect();
    let upgraded = query.upgraded();
    let tab = |slug: &str, label: &str| {
        let classes = format!(
            "tab tab--{}{}",
            if slug.is_empty() { "all" } else { slug },
            if query.character == slug {
                " active"
            } else {
                ""
            },
        );
        html! { a class=(classes) href=(query.href_for_character(slug)) { (label) } }
    };
    let body = html! {
        nav.tabs {
            (tab("", "All"))
            @for c in Character::ALL { (tab(c.slug(), c.label())) }
        }
        form.filters method="get" action="/cards" onchange="this.requestSubmit()" {
            @if !query.character.is_empty() {
                input type="hidden" name="character" value=(query.character);
            }
            select name="type" aria-label="Type" {
                option value="" { "All types" }
                @for t in CardType::ALL {
                    option value=(t.slug()) selected[query.kind == t.slug()] { (t.label()) }
                }
            }
            select name="rarity" aria-label="Rarity" {
                option value="" { "All rarities" }
                @for r in Rarity::ALL {
                    option value=(r.slug()) selected[query.rarity == r.slug()] { (r.label()) }
                }
            }
            select name="cost" aria-label="Cost" {
                option value="" { "All costs" }
                @for (slug, label) in COST_BUCKETS {
                    option value=(slug) selected[query.cost == *slug] { "Cost " (label) }
                }
            }
            input type="search" name="q" value=(query.q) placeholder="Search name or text";
            label.toggle {
                input type="checkbox" name="upgraded" value="1" checked[upgraded];
                " Upgraded"
            }
            button type="submit" { "Filter" }
        }
        p.count { (cards.len()) " cards" }
        div.card-grid {
            @for card in &cards { (card_face(cat, card, upgraded)) }
        }
    };
    layout("Cards", Some(Section::Cards), body)
}

fn stat_row(label: &str, base: Option<i32>, delta: Option<i32>) -> Markup {
    html! {
        @if let Some(value) = base {
            dt { (label) }
            dd {
                (value)
                @if let Some(d) = delta.filter(|d| *d != 0) { " → " span.num--up { (value + d) } }
            }
        }
    }
}

fn keyword_tips(cat: &Catalog, texts: &[&str]) -> Markup {
    let mut ids: Vec<&str> = Vec::new();
    for text in texts {
        for id in cat.keyword_index.mentioned(text) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    let keywords: Vec<_> = ids.iter().filter_map(|id| cat.keyword(id)).collect();
    html! {
        @if !keywords.is_empty() {
            section.tips {
                h2 { "Keywords" }
                @for kw in keywords {
                    div.tip {
                        strong { (title_case(&kw.names[0])) }
                        p { (cat.keyword_index.render(&kw.description, Energy::Colorless, None)) }
                    }
                }
            }
        }
    }
}

fn title_case(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            let mut chars = w.chars();
            chars
                .next()
                .map(|c| c.to_uppercase().chain(chars).collect())
                .unwrap_or_default()
        })
        .collect::<Vec<String>>()
        .join(" ")
}

pub fn card_page(cat: &Catalog, card: &Card) -> Markup {
    let up = card.upgrade.as_ref();
    let traits: Vec<&str> = [
        (card.innate, "Innate"),
        (card.retain, "Retain"),
        (card.ethereal, "Ethereal"),
        (card.exhaust, "Exhaust"),
    ]
    .into_iter()
    .filter_map(|(on, name)| on.then_some(name))
    .collect();
    let mut texts = vec![card.description.as_str()];
    if let Some(up) = up {
        texts.push(&up.description);
    }
    let body = html! {
        div.detail {
            div.detail__faces {
                figure { (card_face(cat, card, false)) figcaption { "Base" } }
                @if up.is_some() {
                    figure { (card_face(cat, card, true)) figcaption { "Upgraded" } }
                }
            }
            div.detail__info {
                h1 { (card.name) }
                dl.stats {
                    dt { "Character" } dd { (card.character.label()) }
                    dt { "Type" } dd { (card.kind.label()) }
                    dt { "Rarity" } dd { (card.rarity.label()) }
                    dt { "Cost" }
                    dd {
                        (card.cost)
                        @if let Some(c) = up.and_then(|u| u.cost).filter(|c| *c != card.cost) {
                            " → " span.num--up { (c) }
                        }
                    }
                    dt { "Target" } dd { (card.target.label()) }
                    (stat_row("Damage", card.damage, up.and_then(|u| u.damage)))
                    (stat_row("Block", card.block, up.and_then(|u| u.block)))
                    (stat_row("Magic number", card.magic_number, up.and_then(|u| u.magic_number)))
                    (stat_row("Hits", card.hit_count, None))
                    @if !traits.is_empty() { dt { "Traits" } dd { (traits.join(", ")) } }
                    @if !card.tags.is_empty() { dt { "Tags" } dd { (card.tags.join(", ")) } }
                    @if up.is_none() { dt { "Upgrade" } dd { "Cannot be upgraded" } }
                    dt { "ID" } dd { code { (card.id) } }
                }
                (keyword_tips(cat, &texts))
                p.links {
                    a href={ "/cards?character=" (card.character.slug()) } { "All " (card.character.label()) " cards" }
                    " · "
                    a href={ "/api/cards/" (card.id) } { "JSON" }
                }
            }
        }
    };
    layout(&card.name, Some(Section::Cards), body)
}

fn relic_energy(relic: &Relic) -> Energy {
    relic.character.map(Energy::of).unwrap_or(Energy::Colorless)
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter(|w| w.chars().next().is_some_and(char::is_uppercase))
        .take(2)
        .filter_map(|w| w.chars().next())
        .collect()
}

/// One relic: an icon disc coloured by tier, then name, tier, text and flavor.
pub fn relic_tile(cat: &Catalog, relic: &Relic) -> Markup {
    let classes = format!(
        "relic tier--{} relic--{}",
        relic.tier.slug(),
        relic.character.map(Character::slug).unwrap_or("shared")
    );
    html! {
        a class=(classes) href={ "/relics/" (relic.id) } {
            span.relic__icon aria-hidden="true" { (initials(&relic.name)) }
            span.relic__body {
                span.relic__name { (relic.name) }
                span.relic__meta {
                    (relic.tier.label()) " · "
                    (relic.character.map(Character::label).unwrap_or("Any character"))
                }
                span.relic__text { (cat.keyword_index.render(&relic.description, relic_energy(relic), None)) }
                @if let Some(flavor) = &relic.flavor { span.relic__flavor { (flavor) } }
            }
        }
    }
}

pub fn relics_page(cat: &Catalog, query: &RelicQuery) -> Markup {
    let relics: Vec<&Relic> = cat.relics.iter().filter(|r| query.matches(r)).collect();
    let body = html! {
        form.filters method="get" action="/relics" onchange="this.requestSubmit()" {
            select name="tier" aria-label="Tier" {
                option value="" { "All tiers" }
                @for t in RelicTier::ALL {
                    option value=(t.slug()) selected[query.tier == t.slug()] { (t.label()) }
                }
            }
            select name="character" aria-label="Character" {
                option value="" { "All characters" }
                option value="shared" selected[query.character == "shared"] { "Shared" }
                @for c in &Character::ALL[..4] {
                    option value=(c.slug()) selected[query.character == c.slug()] { (c.label()) }
                }
            }
            input type="search" name="q" value=(query.q) placeholder="Search name or text";
            button type="submit" { "Filter" }
        }
        p.count { (relics.len()) " relics" }
        @for tier in RelicTier::ALL {
            @let group: Vec<&&Relic> = relics.iter().filter(|r| r.tier == *tier).collect();
            @if !group.is_empty() {
                section.relic-group {
                    h2 { (tier.label()) span.muted { " " (group.len()) } }
                    div.relic-grid { @for relic in group { (relic_tile(cat, relic)) } }
                }
            }
        }
    };
    layout("Relics", Some(Section::Relics), body)
}

pub fn relic_page(cat: &Catalog, relic: &Relic) -> Markup {
    let starters: Vec<&PlayableCharacter> = cat.starters_of(&relic.id).collect();
    let body = html! {
        div.detail.detail--relic {
            div.detail__faces { (relic_tile(cat, relic)) }
            div.detail__info {
                h1 { (relic.name) }
                dl.stats {
                    dt { "Tier" } dd { (relic.tier.label()) }
                    dt { "Character" } dd { (relic.character.map(Character::label).unwrap_or("Any character")) }
                    @if !starters.is_empty() {
                        dt { "Starting relic of" }
                        dd { @for (i, hero) in starters.iter().enumerate() { @if i > 0 { ", " } (hero.name) } }
                    }
                    dt { "ID" } dd { code { (relic.id) } }
                }
                (keyword_tips(cat, &[&relic.description]))
                p.links {
                    a href={ "/relics?tier=" (relic.tier.slug()) } { "All " (relic.tier.label()) " relics" }
                    " · "
                    a href={ "/api/relics/" (relic.id) } { "JSON" }
                }
            }
        }
    };
    layout(&relic.name, Some(Section::Relics), body)
}

pub fn characters_page(cat: &Catalog) -> Markup {
    let body = html! {
        @for hero in &cat.characters {
            section class={ "hero hero--" (hero.id.slug()) } {
                div.hero__head {
                    h2 { (hero.name) }
                    p.hero__stats { (hero.hp) " HP · " (hero.energy) " energy per turn" }
                    p.hero__blurb { (cat.keyword_index.render(&hero.description, Energy::of(hero.id), None)) }
                }
                h3 { "Starting relic" }
                @if let Some(relic) = cat.relic(&hero.starting_relic) {
                    div.relic-grid { (relic_tile(cat, relic)) }
                }
                h3 { "Starting deck " span.muted { (hero.starting_deck.len()) " cards" } }
                div.card-grid.card-grid--deck {
                    @for (card, copies) in deck_counts(cat, hero) {
                        div.deck-slot {
                            (card_face(cat, card, false))
                            @if copies > 1 { span.deck-slot__count { "×" (copies) } }
                        }
                    }
                }
            }
        }
    };
    layout("Characters", Some(Section::Characters), body)
}

/// Distinct starting cards with copy counts, in deck order.
fn deck_counts<'a>(cat: &'a Catalog, hero: &PlayableCharacter) -> Vec<(&'a Card, usize)> {
    let mut out: Vec<(&Card, usize)> = Vec::new();
    for id in &hero.starting_deck {
        let Some(card) = cat.card(id) else { continue };
        match out.iter_mut().find(|(c, _)| c.id == card.id) {
            Some((_, n)) => *n += 1,
            None => out.push((card, 1)),
        }
    }
    out
}

pub fn not_found(what: &str) -> Markup {
    let body = html! {
        div.empty {
            h1 { "Not found" }
            p { (what) }
            p { a href="/cards" { "Back to cards" } }
        }
    };
    layout("Not found", None, body)
}
