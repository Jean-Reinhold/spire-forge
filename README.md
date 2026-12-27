# À la Carnage

Maison Carnage was the best restaurant in the country. One night a hundred years ago, everybody
left and nobody turned off the stove. The food waited. Then it got up.

À la Carnage is a deck-building game for the browser, written in Rust. A cook walks through the
house with a stack of cards and meets what lives there.

**The game is in development.** The rules are being written now, and there is nothing to play yet.

## What the game is about

- **You cook in the middle of a fight.** Put a dish on the stove and serve it when it is done.
  One turn too long, and it burns.
- **You beat a guest or you feed it.** Every guest has health and hunger. When one of the two is
  gone, the guest leaves.
- **Guests show two moves.** You see what comes this turn and what comes next, so you can have
  the soup ready in time.
- **The house is a deck, too.** Every hour it deals three doors. You open one, and the others go
  back into the deck.

## What is in here

| Path | What it is |
| --- | --- |
| [`crates/carnage-core`](crates/carnage-core) | The rules of the game, without any platform code |
| [`crates/library`](crates/library) | An earlier project: a card library for Slay the Spire as a web app. The game does not use it |

## Build

You need [Rust](https://rustup.rs). The version is in `rust-toolchain.toml`.

```sh
cargo test --package carnage-core
```

## Whose is what

À la Carnage is an original game. Its rules, names, texts, pictures and sounds are made for it.

The card library is an unofficial fan project from before the game. The card and relic texts in
`crates/library/data` belong to Mega Crit. [Its README](crates/library/README.md) says where they
come from.
