# Contributing

Bug reports, ideas, balance changes, drawings and code are all welcome.

## Report a bug

Open an [issue](https://github.com/Jean-Reinhold/spire-forge/issues/new/choose). Say what you did,
what you saw and which browser you use. A screenshot helps a lot.

## Change the game

1. Fork the repository and create a branch.
2. Run `trunk serve --open`. The page reloads when you save a file.
3. Make one change per commit.
4. Run the checks below.
5. Open a pull request. Say what changes for the player.

```sh
cargo fmt --all
cargo clippy --workspace --exclude carnage-web --all-targets
cargo clippy --package carnage-web --target wasm32-unknown-unknown --all-targets
cargo test --workspace
```

CI runs the same commands and treats warnings as errors.

## Change a page, a room or a button

[`docs/model`](docs/model) describes every page, every room and every way through the game. A test
takes all of these ways in the real code.

1. Change `docs/model/Carnage.tla` first.
2. Run `scripts/model.sh`. It checks the model and writes the new paths. It needs Java 11 or later.
3. Change the game until `cargo test --package carnage-web` passes.

## Change a card, a guest or a number

Cooks, cards, guests, tools, sauces, spices, stories and stars are tables in
[`crates/carnage-core/src/content`](crates/carnage-core/src/content).

1. Run `cargo balance --runs 500` before the change and keep the output.
2. Change the table. The text of a card writes itself.
3. Run the bot again and compare.
4. Run `cargo reference`. A test fails when the reference is out of date.

Put both results into the pull request. The [balance page](docs/balance.md) says which results we
want.

## Name something

Read [the world](docs/world.md) first. It fixes the names, the words of the rules and the voice.
Rules never joke. The joke is in the name and in the picture.

## Add a drawing

Read the [art style](docs/art-style.md) first. Draw it yourself, in SVG, and do not trace or copy
anything. A new card, tool or guest needs its drawing in [`assets`](assets), under its own name:
`KitchenKnife` is `assets/cards/kitchen-knife.svg`. A test tells you when one is missing.

## Commit messages

Use a type, a scope and a sentence that says what the change does:

```
feat(web): play a card with a second tap on a phone
fix(core): say it right when there is only one
balance(cooks): give Moss and Luc more health than Berta
```

Types are `feat`, `fix`, `balance`, `refactor`, `style`, `docs`, `test` and `ci`. A scope is a crate or
a part of the game.

## Be kind

Assume that others mean well. Criticise the work and not the person.
