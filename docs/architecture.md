# Architecture

À la Carnage is a Cargo workspace. The rules know nothing about the browser, so the same code runs
in the game, in the tests and in the bot.

```mermaid
flowchart LR
  core["carnage-core<br>rules, cards and guests"]
  audio["carnage-audio<br>synthesised sound"]
  web["carnage-web<br>browser shell"]
  bot["carnage-bot<br>balance and reference"]
  art["assets/*.svg"]
  model["docs/model<br>paths in TLA+"]
  page["GitHub Pages"]

  core --> web
  core --> bot
  audio --> web
  art --> web
  model -->|a test takes every path| web
  web -->|trunk build| page
```

| Crate | What it does | Depends on the browser |
| --- | --- | --- |
| [`carnage-core`](../crates/carnage-core) | Tables of content, a fight, the way through the house, progress | No |
| [`carnage-audio`](../crates/carnage-audio) | Makes every effect and the music from numbers | No |
| [`carnage-bot`](../crates/carnage-bot) | Plays whole runs, prints the balance, writes the reference | No |
| [`carnage-web`](../crates/carnage-web) | Shows pages, listens, plays sound, stores progress | Yes |

[`crates/library`](../crates/library) is an earlier project, and the game does not use it.

## A fight

[`Fight`](../crates/carnage-core/src/fight/mod.rs) is moved with an `Act`: play a card, serve a dish,
stoke the fire, open a sauce, answer a question, end the turn. An act puts `Step`s into a queue, and
the fight works through them until the queue is empty or a card has a question. Reactions go to the
front of the queue, so they happen before the rest of a card.

There is no clock and no global random number in the crate. The same seed and the same acts always
give the same fight. Four things follow from that:

- A stored fight is only a seed and a list of acts.
- The bot can try a whole turn on a copy of the table before it plays it.
- The large sign over a guest does not guess. It plays the turn of the guests on a copy and shows
  what arrives.
- A bug report with a seed is a test.

A fight writes down what happens as a list of `Event`s, such as `Struck`, `Served` or `GuestLeaves`.
The shell turns them into picture and sound. The rules never read them.

## A run

[`Run`](../crates/carnage-core/src/run/mod.rs) holds everything between two fights. It is a state
machine, and the player moves it with a `Choice`:

```mermaid
stateDiagram-v2
  [*] --> Lunch
  Lunch --> Doors: a gift from the Mother
  Doors --> Fight: guests or dinner
  Doors --> Room: stove, shop, pantry, story
  Room --> Doors: next hour
  Room --> Fight: somebody wakes up
  Fight --> Loot: everybody has left
  Loot --> Doors: next hour or next floor
  Fight --> Over: the cook falls, or the Hearth goes out
  Over --> [*]
```

If the rules change while a fight is stored and an act does not fit any more, the fight starts again
from the beginning.

## The content

Everything that a designer edits is a plain table in
[`crates/carnage-core/src/content`](../crates/carnage-core/src/content): cooks, cards, guests, tools,
sauces, spices, stories, stars. A table entry has no logic. An effect is an enum variant, and the
fight matches on it.

The text of a card is not in its table. [`text.rs`](../crates/carnage-core/src/text.rs) writes it from
the same effects that the fight carries out, so text and rule cannot disagree. In a fight it writes
the numbers that count at this moment.

[`docs/reference.md`](reference.md) is written from the tables. A test fails when it is out of date
or when a drawing is missing.

## The way through the game

[`flow.rs`](../crates/carnage-web/src/flow.rs) knows which pages are open, which run is played, what
the player holds and what the browser keeps. A `Command` goes in and `News` come out: another page,
the next stage, something at the table. [`app.rs`](../crates/carnage-web/src/app.rs) turns the news
into picture and sound.

Nothing in `flow.rs` needs a browser. A test takes every path that a player can take, and it presses
the buttons that the pages really have. The paths come from a [model in TLA+](model/README.md), which
also checks what must hold on all of them.

## Pages

A page is a function from the state to HTML, built with [`maud`](https://maud.lambda.xyz).
[`morph.rs`](../crates/carnage-web/src/ui/morph.rs) then brings the browser into that shape and leaves
alone what stays the same. So movement, focus and scroll positions survive when the state changes. A
button carries its command as JSON in `data-do`, and one listener on the page handles all of them.

The state is always ahead of the picture. When the guests act, the rules are done at once, and
[`show.rs`](../crates/carnage-web/src/show.rs) plays the events one beat after the other. A click while
the guests act makes it faster. Style sheets do most of the movement, and
[`motion.rs`](../crates/carnage-web/src/ui/motion.rs) does what they cannot: cards that fly between hand
and piles, and numbers that rise from a hit.

Things that somebody can hold look like cut paper with a line in ink. Things that belong to the page
are glass, which blurs the scene behind it. If the system asks for less transparency, the glass is
solid. If it asks for less motion, the game starts with "Steady hands", and nothing shakes or flies.

## Controls

A mouse or a finger presses the buttons, or drags a card to where it belongs.
[`input.rs`](../crates/carnage-web/src/input.rs) reduces keyboard and controllers to a few wishes, such
as "left", "confirm" or "end the turn". [`focus.rs`](../crates/carnage-web/src/ui/focus.rs) moves the
focus: first within the hand or the row of guests, then to whatever lies in that direction.

Browsers have no events for the buttons of a controller, so the game reads all controllers once a
frame. The page shows the signs of the device that the player used last, and a PS5 controller has
its own.

## Saving

Everything is in the local storage of the browser:

| Key | Content | Written |
| --- | --- | --- |
| `carnage.run` | The current run | After every step |
| `carnage.progress` | Cooks, stars, the book, explained hints | After every step |
| `carnage.order` | Cook and stars of the next run | When one is chosen |
| `carnage.settings` | Sound, speed, hints | On every change |

If the progress cannot be read at all, the game keeps a copy in `carnage.unreadable` before it starts
a new one. After the first step of a run, the game asks the browser not to clear the storage when the
disk gets full.

## Building and publishing

[`ci.yml`](../.github/workflows/ci.yml) runs on every push and every pull request:

```mermaid
flowchart LR
  push --> check["Format, lint, test"]
  push --> build["Build the site"]
  check --> deploy["Publish to GitHub Pages"]
  build --> deploy
```

Only `master` is published. All links in the build are relative, so it also works from any folder of
any web server.

[`model.yml`](../.github/workflows/model.yml) checks the model of the paths when it changes.
