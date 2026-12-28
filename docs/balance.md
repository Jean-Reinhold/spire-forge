# Balance

We measure how hard the game is. A bot plays whole runs without a screen: it fights, chooses doors,
shops and seasons its cards. Two thousand runs take five seconds.

```sh
cargo balance --runs 500 --stars 0
```

This plays 500 runs with each of the four cooks. `--cook moss` plays only one of them. `--guests`
adds what every table costs, `--cards` adds how often runs with a card or a tool were won, and
`--trace 7` prints a single run as a text.

## How the bot plays

In a fight, it tries whole turns on copies of the table, lets the guests answer, and takes the turn
that looks best afterwards. It does not plan further than that. Outside of a fight, it follows simple
rules, like somebody who has read the guide once.

Compare its numbers with each other and not with your own.

## The stars

Wins in 500 runs with each cook:

| Stars | Berta | Moss | Luc | Olli | All |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 63% | 45% | 42% | 47% | 49% |
| 1 | 50% | 33% | 30% | 38% | 38% |
| 2 | 39% | 20% | 22% | 27% | 27% |
| 3 | 31% | 20% | 22% | 25% | 25% |
| 4 | 26% | 13% | 14% | 21% | 18% |
| 5 | 17% | 9% | 9% | 10% | 11% |

With 500 runs, a difference of 5 points can be luck.

## Where runs end

The same 2,000 runs without stars:

| Floor | Runs that got there | Runs that ended there |
| --- | ---: | ---: |
| The Cellar | 2,000 | 132 |
| The Kitchen | 1,868 | 157 |
| The Dining Hall | 1,711 | 198 |
| The Hearth | 1,513 | 527 |

The other 986 runs were won. The Mousetrap ends most of the runs in the Cellar, and only when
somebody opened a door with a big appetite.

## Beaten or full

How the Hearth went out in the won runs:

| Cook | Put out | Fed |
| --- | ---: | ---: |
| Berta | 316 | 0 |
| Moss | 67 | 159 |
| Luc | 7 | 203 |
| Olli | 214 | 20 |

Both ways work, and each cook leans to one side. That is what we want.

## What we want

- Every star is harder than the one before.
- No cook wins twice as often as another one.
- Normal guests cost health, and big appetites and bosses end runs.
- Both endings happen.
- A tool that is good for everybody has a price.

## What is still off

- Berta wins more often than the others at every level, and with four stars twice as often as Moss.
- The third star changes little.
- The bot never feeds the Hearth with Berta. None of her own cards feeds anybody, only some from the
  pantry do.

A change that improves one of these points is welcome. [CONTRIBUTING.md](../CONTRIBUTING.md) says how
to propose it.
