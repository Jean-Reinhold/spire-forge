# The paths through the game

A player can press any button, put a sauce back, close the browser in the middle of a fight, or
come back a week later. This folder describes everything that can happen around the fights as a
formal model in [TLA+](https://lamport.azurewebsites.net/tla/tla.html) and checks what must hold
on every path. A test then takes the same paths in the real game.

| File | Purpose |
| --- | --- |
| [`Carnage.tla`](Carnage.tla) | Every page, button and room, and what the browser stores. Each rule names the function that it stands for |
| [`Carnage.cfg`](Carnage.cfg) | The bounds of the check, and the properties |
| [`Paths.tla`](Paths.tla), [`Paths.cfg`](Paths.cfg) | Print each step once in every kind of situation |
| [`paths.txt`](paths.txt) | These steps as a tree. `scripts/model.sh` writes it, and the test reads it |

A fight is a single step of the model. How it ends is left open: the guests are beaten, they are
full, or the cook falls. So the properties hold for every fight.

## The pages

```mermaid
flowchart TD
  title[Front door] -->|Go in| cooks[Choose a cook]
  title -->|Dish of the day| dish[Who cooks today]
  title -->|Go on| doors
  title --> pages[Book, help, settings]
  cooks --> lunch[Lunch box]
  dish --> lunch
  lunch --> doors[Three doors]
  doors -->|Guests, Big Appetite, Dinner| fight[Fight]
  doors --> room[Small stove, shop, pantry, covered dish]
  fight -->|Everybody has left| loot[What is left on the table]
  loot -->|Next hour or next floor| doors
  room -->|Next hour| doors
  room -->|Somebody wakes up| fight
  fight -->|The cook falls| over[End of the night]
  fight -->|The last dinner| over
  over -->|Go in again| lunch
  over -->|Somebody else| cooks
  over --> title
```

The deck, the house, the piles and the menu can lie on top of every page of a run.

## What holds on every path

| Property | What it says |
| --- | --- |
| `EveryButtonWorks` | A button that is on a page changes something |
| `NobodyIsStuck` | Every room has a button that leads on |
| `HomeIsNear` | From everywhere, buttons lead to the front door in three presses or fewer |
| `PagesDoNotPileUp` | Two pages lie on top of the game at most, and Back closes one after the other |
| `NothingIsUnsaved` | Whenever the browser closes, the run is stored as it is |
| `NoRunIsLost` | A run that was started waits in the storage or is in the book |
| `NoRunEndsUnasked` | A run that waits ends only on a page that says so |
| `ARunCountsOnce` | No run is in the book twice |
| `ADishCountsOnce` | A day has one dish, and only the first try of it counts |
| `TheBookOnlyGrows` | What is in the book stays there |
| `AllInOrder` | One hour follows the other, and nobody goes upstairs before the boss has left |
| `OnlyTheHearthWins` | Only the last dinner wins the night |
| `NoSauceIsLost` | Nobody loses a sauce without a word because the apron is full |
| `AgainIsTheSame` | "Go in again" sends in the same cook |

The checker goes through all 4.1 million states of two runs in half a minute. The floors have two
hours before dinner there instead of seven. The first hour has its own rule and all others share
one, so more hours show nothing new.

## What the model found

The first version of the pages broke three of these properties. `Repaired` in the configuration
names the rules that changed. Leave a name out to see the shortest path to the defect.

| Name | Before | Now |
| --- | --- | --- |
| `day` | Whoever left the dish of the day and opened it again got a new one, and both counted as the first try | It goes on with the one that waits |
| `asked` | One tap on "Dish of the day" ended the run that was waiting, and nothing had said so | A page comes first. It shows who cooks today and which run would end |
| `apron` | Two sauces at once went into an apron with room for one, and the other was gone | It becomes 20 coins, and the page says so |

## The game follows the model

[`paths.rs`](../../crates/carnage-web/src/flow/tests/paths.rs) takes all steps of `paths.txt` in
the real code, more than 3,000 of them, in half a second. A step only counts if the page really
has its button. After every step, the test compares the whole state with the model: the page, the
room and what still lies in it, the stored run, and the book.

The paths know no poor cooks and no odd tools. Another test covers those: in
[`tests.rs`](../../crates/carnage-web/src/flow/tests.rs), eight players press 28,000 random buttons,
and none of them may be dead or refused.

## Change a rule

1. Change `Carnage.tla` first.
2. Run `scripts/model.sh`. It needs Java 11 or later. If a property breaks, it prints the shortest
   path to the problem.
3. Change the game until `cargo test --package carnage-web` passes.

`scripts/model.sh paths` only writes the tree again, in a second. CI runs the whole check when the
model changes, and it fails when `paths.txt` is out of date.

## Limits

- The model has one open tab. Two tabs that play the same run can both write it down.
- It knows coins, cards and tools only by what they change on a path.
- The fight itself is not in it. The bot plays that part.
