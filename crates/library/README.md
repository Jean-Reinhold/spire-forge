# Card library

A Rust web app that recreates the Slay the Spire card library. It has all 367 cards, all 180 relics and the four starting characters, drawn in the game's card and relic formats. This is the base copy. Custom cards and relics come next.

The server is [axum](https://github.com/tokio-rs/axum) with [maud](https://maud.lambda.xyz/) templates. The pages work without JavaScript.

## Run

```sh
cargo run --package spire-library
```

Open <http://127.0.0.1:3000>. To listen on another address, set `SPIRE_ADDR`:

```sh
SPIRE_ADDR=0.0.0.0:8080 cargo run --release --package spire-library
```

The binary embeds `data/` and `static/` at build time. A release build is one self-contained file.

## Pages

| Path | Shows |
| --- | --- |
| `/cards` | Card library with character tabs, type, rarity and cost filters, text search, and an upgraded toggle |
| `/cards/{id}` | Base and upgraded card, stats, keyword tooltips |
| `/relics` | Relics grouped by tier, with tier, character and text filters |
| `/relics/{id}` | One relic with keyword tooltips |
| `/characters` | HP, energy, starting relic and starting deck for each character |

## Card format

`static/style.css` draws every card with CSS. There is no game art.

- The frame and cost orb take the character colour. Ironclad is red, Silent green, Defect blue, Watcher purple, colorless grey and curses dark violet.
- The name banner and the art border take the rarity colour. Common, basic and special are grey, uncommon is blue and rare is gold.
- The art window shape follows the card type. Attacks have a curved bottom, powers an arched top, and skills, statuses and curses a plain rectangle.
- Keywords print in gold. On an upgraded card, the name, the changed numbers and a changed cost print in green.
- `[R]`, `[G]`, `[B]` and `[W]` in text draw red, green, blue and purple energy orbs. `[E]` draws the orb of the card's own character.

Relics show as a disc in the tier colour with the relic's initials, followed by name, tier, text and flavor.

## JSON API

All list endpoints accept the same query parameters as the HTML pages.

| Path | Returns |
| --- | --- |
| `/api/cards?character=&type=&rarity=&cost=&q=&upgraded=1` | Matching cards |
| `/api/cards/{id}` | One card, or 404 |
| `/api/relics?tier=&character=&q=` | Matching relics. `character=shared` returns relics every character can find |
| `/api/relics/{id}` | One relic, or 404 |
| `/api/characters` | The four characters |
| `/api/keywords` | Keyword definitions used for highlighting and tooltips |

## Data

The JSON files in `data/` hold all game content. To customize a card or relic, edit the file and start the server again. On startup, the server checks the data and stops with a message that names the file and the problem. It checks for:

- malformed JSON, and misspelled or unknown fields,
- duplicate card or relic ids,
- starting decks or starting relics that point to ids that do not exist.

Run `cargo test --package spire-library` to make the same checks without starting the server.

### `data/cards.json`

```json
{
  "id": "BASH",
  "name": "Bash",
  "character": "ironclad",
  "type": "attack",
  "rarity": "basic",
  "cost": 2,
  "target": "enemy",
  "description": "Deal 8 damage.\nApply 2 Vulnerable.",
  "damage": 8,
  "magic_number": 2,
  "upgrade": { "damage": 2, "magic_number": 1, "description": "Deal 10 damage.\nApply 3 Vulnerable." }
}
```

| Field | Values |
| --- | --- |
| `character` | `ironclad`, `silent`, `defect`, `watcher`, `colorless`, `curse` |
| `type` | `attack`, `skill`, `power`, `status`, `curse` |
| `rarity` | `basic`, `common`, `uncommon`, `rare`, `special`, `curse` |
| `cost` | A number, `"x"`, or `"unplayable"`. An unplayable card has no cost orb |
| `target` | `enemy`, `all_enemies`, `self`, `self_and_enemy`, `all`, `none` |
| `damage`, `block`, `magic_number`, `hit_count` | Optional base values |
| `exhaust`, `ethereal`, `innate`, `retain` | Optional, default `false` |
| `upgrade` | Optional. Stat fields are deltas, `cost` is the new cost, `description` is the full upgraded text. A card without `upgrade` cannot be upgraded |

The page shows the `description` text exactly as written. The stat fields do not change the text. If you change `damage`, also change the number in `description`.

### `data/relics.json`

`id`, `name`, `tier` (`starter`, `common`, `uncommon`, `rare`, `boss`, `shop`, `special`), `description`, an optional `flavor`, and an optional `character` for relics that only one character can find.

### `data/characters.json` and `data/keywords.json`

Each character has `hp`, `energy`, a `starting_relic` id and a `starting_deck` list of card ids, one entry per copy. Each keyword has the `names` that the page highlights in gold and the tooltip `description`.

## Where the data came from

The base data is from [nkhoit/spire-archive](https://github.com/nkhoit/spire-archive) at commit `4e6b0e0`, which extracts it from the game files. I checked every card and relic against the [Slay the Spire wiki](https://slaythespire.wiki.gg/wiki/Cards_List) and made these changes:

- Removed Impulse, Unraveling and Discerning Monocle. They are in the game code, but the game never gives them to the player.
- Added the nine generated cards that the extract did not have. These are Shiv, Miracle, Smite, Safety, Insight, Through Violence, Expunger, Beta and Omega.
- Fixed upgraded text where the extract changed only the first copy of a repeated number. Flex+, Bane+, Dodge and Roll+, Halt+, Fasting+ and Uppercut+ had this problem. Body Slam+, Grand Finale+, Bouncing Flask+, Sword Boomerang+, Tantrum+, Reprogram+ and Searing Blow+ had other upgrade text errors.
- Restored energy icons that the extract dropped from Deva Form, Fasting and Follow-Up.
- Restored numbers that the extract dropped from Genetic Algorithm, Ritual Dagger, Happy Flower, Nunchaku and Sundial.
- Set `character` on all 40 character-specific relics. The extract marked only 11.

Where the wiki and the game's own text use different words, this repository keeps the game text.

## Legal

This is an unofficial fan project. Slay the Spire and its card, relic and character names and text belong to Mega Crit. The repository has no game art, sounds or code.
