//! HTTP routes: HTML pages, the JSON API and the stylesheet.

use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use maud::Markup;
use serde_json::json;

use crate::catalog::{Card, Catalog, Keyword, PlayableCharacter, Relic};
use crate::query::{CardQuery, RelicQuery};
use crate::views;

type Shared = State<Arc<Catalog>>;

pub fn router(catalog: Arc<Catalog>) -> Router {
    Router::new()
        .route("/", get(|| async { Redirect::to("/cards") }))
        .route("/cards", get(cards_page))
        .route("/cards/{id}", get(card_page))
        .route("/relics", get(relics_page))
        .route("/relics/{id}", get(relic_page))
        .route("/characters", get(characters_page))
        .route("/api/cards", get(api_cards))
        .route("/api/cards/{id}", get(api_card))
        .route("/api/relics", get(api_relics))
        .route("/api/relics/{id}", get(api_relic))
        .route("/api/characters", get(api_characters))
        .route("/api/keywords", get(api_keywords))
        .route("/static/style.css", get(stylesheet))
        .fallback(|| async {
            (
                StatusCode::NOT_FOUND,
                views::not_found("No page at this address."),
            )
        })
        .with_state(catalog)
}

async fn cards_page(State(cat): Shared, Query(q): Query<CardQuery>) -> Markup {
    views::cards_page(&cat, &q)
}

async fn card_page(State(cat): Shared, Path(id): Path<String>) -> Response {
    match cat.card(&id) {
        Some(card) => views::card_page(&cat, card).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            views::not_found(&format!("No card with id {id}.")),
        )
            .into_response(),
    }
}

async fn relics_page(State(cat): Shared, Query(q): Query<RelicQuery>) -> Markup {
    views::relics_page(&cat, &q)
}

async fn relic_page(State(cat): Shared, Path(id): Path<String>) -> Response {
    match cat.relic(&id) {
        Some(relic) => views::relic_page(&cat, relic).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            views::not_found(&format!("No relic with id {id}.")),
        )
            .into_response(),
    }
}

async fn characters_page(State(cat): Shared) -> Markup {
    views::characters_page(&cat)
}

async fn api_cards(State(cat): Shared, Query(q): Query<CardQuery>) -> Json<Vec<Card>> {
    Json(cat.cards.iter().filter(|c| q.matches(c)).cloned().collect())
}

async fn api_card(State(cat): Shared, Path(id): Path<String>) -> Response {
    match cat.card(&id) {
        Some(card) => Json(card.clone()).into_response(),
        None => api_not_found("card", &id),
    }
}

async fn api_relics(State(cat): Shared, Query(q): Query<RelicQuery>) -> Json<Vec<Relic>> {
    Json(
        cat.relics
            .iter()
            .filter(|r| q.matches(r))
            .cloned()
            .collect(),
    )
}

async fn api_relic(State(cat): Shared, Path(id): Path<String>) -> Response {
    match cat.relic(&id) {
        Some(relic) => Json(relic.clone()).into_response(),
        None => api_not_found("relic", &id),
    }
}

async fn api_characters(State(cat): Shared) -> Json<Vec<PlayableCharacter>> {
    Json(cat.characters.clone())
}

async fn api_keywords(State(cat): Shared) -> Json<Vec<Keyword>> {
    Json(cat.keywords.clone())
}

fn api_not_found(kind: &str, id: &str) -> Response {
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": format!("no {kind} with id {id}") })),
    )
        .into_response()
}

async fn stylesheet() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        include_str!("../static/style.css"),
    )
}
