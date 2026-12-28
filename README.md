<p align="center">
  <a href="https://jean-reinhold.github.io/spire-forge/"><img src="docs/media/banner.webp" alt="À la Carnage. Dinner is a hundred years late, and it got up."></a>
</p>

<p align="center">
  <a href="https://jean-reinhold.github.io/spire-forge/"><b>Play in the browser</b></a> ·
  <a href="docs/guide.md">Player's guide</a> ·
  <a href="docs/reference.md">Every card and guest</a> ·
  <a href="docs/design.md">Design</a>
</p>

<p align="center">
  <a href="https://github.com/Jean-Reinhold/spire-forge/actions/workflows/ci.yml"><img src="https://github.com/Jean-Reinhold/spire-forge/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/Rust-2024-d8432f" alt="Rust 2024">
</p>

Maison Carnage was the best restaurant in the country. One night a hundred years ago, everybody
left and nobody turned off the stove. The food waited. Then it got up.

À la Carnage is an original deck-building game. It is written in Rust and runs in the browser, on
a computer, a tablet or a phone. There is nothing to install.

![A fight: a roast goes on the stove, the guests act, and one turn later it is served](docs/media/fight.webp)

## Cook in the middle of the fight

- **Cooking takes time.** Put a dish on the stove now and serve it when it is done. Wait too long,
  and it burns.
- **Beat a guest or feed it.** Every guest has health, and most of them are hungry. When one of the
  two is gone, the guest leaves. A full guest tips.
- **Guests show two moves.** You see what comes this turn and what comes after that, so the soup
  can be ready in time.
- **Every card is good for something.** Once in every turn, you can throw a card into the fire and
  pay with it.
- **The house is a deck, too.** In every hour it deals three doors. You open one, and the others go
  back into the deck.

## The four cooks

<table>
  <tr>
    <td width="50%"><img src="docs/media/berta.webp" alt="Berta at the table of the Wedding Cake"></td>
    <td width="50%"><img src="docs/media/moss.webp" alt="Moss in front of the Hearth"></td>
  </tr>
  <tr>
    <td width="50%"><b>Berta, the Butcher,</b> sharpens her knife. She decides whether one big cut or many small ones are better.</td>
    <td width="50%"><b>Moss, the Forager,</b> finds small free cards. Some of them are mushrooms, and nobody knows them yet.</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/media/luc.webp" alt="Luc and his cake at the table of the Barrel"></td>
    <td width="50%"><img src="docs/media/olli.webp" alt="Olli at the table of the Espresso Machine"></td>
  </tr>
  <tr>
    <td width="50%"><b>Luc, the Pastry Chef,</b> builds a cake. The higher a layer sits, the more it does. A bite knocks one off.</td>
    <td width="50%"><b>Olli, the Dishwasher,</b> piles up plates and throws them. At ten plates the pile falls, and it falls on everybody.</td>
  </tr>
</table>

## What is in it

<table>
  <tr>
    <td align="right"><b>138</b></td>
    <td>cards. Every cook has 27 of their own</td>
  </tr>
  <tr>
    <td align="right"><b>9</b></td>
    <td>spices. Each one changes a card for the rest of the run</td>
  </tr>
  <tr>
    <td align="right"><b>41</b></td>
    <td>guests on four floors. Seven of them are bosses</td>
  </tr>
  <tr>
    <td align="right"><b>44</b></td>
    <td>tools that work by themselves, and 15 sauces that work once</td>
  </tr>
  <tr>
    <td align="right"><b>16</b></td>
    <td>stories under covered dishes, each with a decision</td>
  </tr>
  <tr>
    <td align="right"><b>5</b></td>
    <td>stars. Each one makes the house harder</td>
  </tr>
  <tr>
    <td align="right"><b>2</b></td>
    <td>endings. You can put the last fire out, or you can feed it</td>
  </tr>
</table>

![All 41 guests](docs/media/guests.webp)

There is also a dish of the day: the same cook, the same doors and the same luck for everybody.

<table>
  <tr>
    <td width="50%"><img src="docs/media/cooks.webp" alt="Choosing a cook"></td>
    <td width="50%"><img src="docs/media/doors.webp" alt="Three doors"></td>
  </tr>
  <tr>
    <td width="50%">Each cook plays differently. Berta is ready, and the others follow.</td>
    <td width="50%">The windows of the doors show who is inside.</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/media/shop.webp" alt="Crumb's corner"></td>
    <td width="50%"><img src="docs/media/story.webp" alt="A story"></td>
  </tr>
  <tr>
    <td width="50%">Crumb sells what turned up and does not say where.</td>
    <td width="50%">A story says what can happen, and how likely it is.</td>
  </tr>
</table>

The browser keeps your run after every card. Close the page in the middle of a fight, and you go on
right there. If you never played, the Mother explains every thing when it matters for the first
time. She is a sourdough starter, and she is older than the house.

On a phone, one thumb is enough. A controller works there, too:

![The title, a fight, a card and the doors on a phone](docs/media/phones.webp)

## Controls

| | Mouse and touch | Keyboard | PS5 controller | Xbox controller |
| --- | --- | --- | --- | --- |
| Look at a card | Tap it | `1` to `9` | Left stick | Left stick |
| Play it | Tap it again, or drag it | The same key | Cross | `A` |
| Put it into the fire | Drag it there | `F` | Square | `X` |
| Serve a dish | Drag the pan, or tap it twice | `Shift` and `1` to `4` | Cross | `A` |
| End the turn | Button | `E` | Triangle | `Y` |

The [guide](docs/guide.md#controls) has all of them.

## How it is made

No game engine and no audio files.

- **Rules:** [`carnage-core`](crates/carnage-core) knows no browser and no clock. The same seed and
  the same choices always give the same run. The text of a card is written from the data that the
  rules carry out, so the two cannot disagree.
- **Pages:** [`carnage-web`](crates/carnage-web) builds every page in Rust and changes only what is
  different. The drawings are SVG files, made for this game.
- **Sound:** [`carnage-audio`](crates/carnage-audio) makes 49 effects and a waltz in five layers
  from numbers when the game starts.
- **Balance:** [`carnage-bot`](crates/carnage-bot) plays two thousand runs in five seconds, so a
  change to a number is measured and not guessed.
- **Paths:** [`docs/model`](docs/model) describes every page, room and button in TLA+. A checker
  goes through 4.1 million states: no run gets lost, and no button leads nowhere. A test then takes
  the same paths in the real game.

The [architecture page](docs/architecture.md) explains the rest.

## Build it

You need [Rust](https://rustup.rs) and [Trunk](https://trunk-rs.github.io/trunk/). The right version of Rust
installs itself.

```sh
git clone https://github.com/Jean-Reinhold/spire-forge.git
cd spire-forge
cargo install --locked trunk
trunk serve --open
```

| Command | What it does |
| --- | --- |
| `cargo test --workspace` | Runs all tests |
| `cargo balance --runs 100` | Lets the bot play 100 runs with every cook |
| `cargo reference` | Writes the tables in `docs/reference.md` |
| `scripts/model.sh` | Checks every path through the game |

## Read more

| Page | For |
| --- | --- |
| [Player's guide](docs/guide.md) | Rules, controls and advice for the first nights |
| [Reference](docs/reference.md) | Every card, tool and guest, written from the game |
| [Design](docs/design.md) | The rules, and why they are like this |
| [World](docs/world.md) | Story, names, words and voice |
| [Balance](docs/balance.md) | How hard the game is, measured |
| [Architecture](docs/architecture.md) | The crates, a fight, saving and publishing |
| [Paths](docs/model/README.md) | Every way through the game, as a model that a machine checks |
| [Sound](docs/sound.md) | How the music works |
| [Art style](docs/art-style.md) | Colours and rules for new drawings |

Ideas, bug reports and drawings are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md).

## Whose is what

The rules, names, texts, pictures and sounds of À la Carnage are made for it. The fonts in
[`assets/fonts`](assets/fonts) are under the SIL Open Font License.

[`crates/library`](crates/library) is an earlier project: an unofficial card library for Slay the
Spire, as a web app. The game does not use it. The card and relic texts in `crates/library/data`
belong to Mega Crit, and [its README](crates/library/README.md) says where they come from.
