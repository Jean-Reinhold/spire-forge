# Sound

There is no audio file in this repository. [`carnage-audio`](../crates/carnage-audio) makes every
sound from numbers when the game starts. It has no dependencies, and its output is the same every
time.

## Effects

A kitchen is full of sounds, so the effects are made of what a kitchen has: iron, lids, blades,
porcelain, wood, steam and fire. An effect is a short recipe of a few such voices, and all 49 recipes
are in [`sfx.rs`](../crates/carnage-audio/src/sfx.rs).

- A dish that goes on the stove sizzles, and a bell rings when it is done.
- Blows sound a little different every time. Bells and tunes stay in tune.
- Plates that come one after the other climb in pitch, in the key of the music. So a player hears how
  high the pile is.
- What happens to a guest comes from the right, and what happens to the cook comes from the left.

The same sound cannot start twice within a few hundredths of a second, and a limiter at the end keeps
many sounds at once from clipping.

## Music

The music is an original piece for this game: a waltz of 32 bars in D minor, at 150 beats per minute.
It limps a little, because the second beat always comes too early. The accordion tells the tune,
climbs, remembers better days in F major, and comes home late.

It loops, and it has five layers.

| Layer | Instrument | When you hear it |
| --- | --- | --- |
| Simmer | Soft chords, like a pot on a low flame | Everywhere |
| Strings | Plucked strings: the bass, and two chords after it | Everywhere, until the night is over |
| Reed | An accordion with the tune | At the front door, with somebody to talk to, and in fights |
| Pots | Pots, lids and spoons | In fights |
| Dinner | A tuba and a dinner bell | Only against a boss |

The layers always run together. The game only changes how loud each one is, so the music never has to
start again when somebody opens a door.

The echo is a room with tiles. It is made from numbers, too.

## In the browser

[`audio.rs`](../crates/carnage-web/src/audio.rs) renders one effect or one bar of music in every frame,
so the page never waits for the sound. Browsers allow sound only after the first touch, so the game
starts it then. In a tab that nobody looks at, it stops.
