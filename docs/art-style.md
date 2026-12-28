# Art style

Everything in À la Carnage is drawn for it, as SVG and by hand. The pictures look like shapes
that somebody cut out of coloured paper and printed with a thick black line, like the menu of an
old restaurant. Nothing is a photo, and nothing is taken from another game, film or brand.

## The line and the light

- Every shape has a line in ink, 6 units wide in a figure and 4 units wide in a small picture.
  Corners and ends are round.
- Colours are flat. There are no gradients, no filters, no blur and no transparency below 0.6.
- Light comes from the top left. A figure has at most three tones of a colour: the shape, one
  darker piece at the bottom right, and one small light piece at the top left. Tones have no line.
- Shapes are a little crooked, as if a hand had cut them. Nothing is perfectly round or straight,
  except for things that were made by a machine.

## Colours

| Name | Colour | Used for |
| --- | --- | --- |
| Ink | `#1f1720` | Every line, pupils, holes |
| Night | `#2b2440` | Deep shadows |
| Plum | `#5a3557` | Shadows on warm things, wine, onions |
| Cream | `#fff6df` | Lights, plates, eyes, steam |
| Paper | `#f4e6c8` | Dough, aprons, labels |
| Butter | `#f2c14e` | Light, cheese, gold |
| Mustard | `#d99a2b` | The dark side of butter |
| Tomato | `#d8432f` | Danger, meat, fire |
| Wine | `#8f2436` | The dark side of tomato |
| Salmon | `#f08a6b` | Skin that is not skin, shrimps, warm lights |
| Olive | `#7d8c3a` | Pickles, herbs |
| Basil | `#3f6b45` | The dark side of olive |
| Mint | `#a9d3b0` | Jelly, frost, cold lights |
| Sky | `#6fa3b8` | Water, cold steel |
| Steel | `#9aa6ad` | Pots, knives, machines |
| Iron | `#5f6b75` | The dark side of steel |
| Wood | `#a5683a` | Handles, boards, crusts |
| Bark | `#6e4327` | The dark side of wood |

No other colours. If a picture needs a skin tone, take one of `#f0c39a`, `#c98d62` or `#8a5a3c`,
with the next darker one as its shadow.

## Faces

Guests are things that got up, so the thing comes first and the face second. Eyes are cream with
an ink pupil, and they look at the cook. A mouth is one line or one dark shape. A face shows one
clear mood: polite, tired, proud, offended. Nobody grins like a monster. They are hungry, not evil.

## Formats

| What | Canvas | Rules |
| --- | --- | --- |
| Guest | `0 0 240 240` | Stands on `y = 226`, fills about 200 units, looks to the left |
| Boss | `0 0 320 320` | Stands on `y = 304`, looks to the left |
| Cook | `0 0 240 300` | Stands on `y = 288`, looks to the right |
| Card picture | `0 0 160 100` | One thing, large, on a full flat background with one second shape behind it |
| Tool, sauce, spice, sign | `0 0 64 64` | One thing without a background, readable at 24 pixels |
| Scene | `0 0 1600 900` | Dark and calm. The middle stays free for cook and guests |

A file is one `<svg>` element with a `viewBox` and nothing else around it. It has no `id`, no
`<defs>`, no text, no `class`, no script and no link. Every colour stands in the shape itself.
Numbers have one decimal at most. A guest has less than 5 kB, a small picture less than 1.5 kB.
