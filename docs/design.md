# Design

This page fixes the rules of À la Carnage and says why they are the way they are.
[The world](world.md) has the story, the names and the words.

The game belongs to a genre with well-known basics: a deck that grows during a run, a hand of
cards, something to pay them with, and bosses. What it builds on top is its own, and it comes
from one idea: **you cook in the middle of the fight.** Cooking takes time. So the question in
this game is less *what* you play than *when* it is ready.

## A fight

A cook stands at the stove. One to four guests are at the table, and they are hungry.

### Your turn

1. Your Block from the last turn is gone.
2. Every dish on the stove cooks one step.
3. You have 3 Heat.
4. You draw until you hold 5 cards. You always draw at least 1, and 9 is the most you can hold.

Then you do these things in any order:

- **Play a card** and pay its Heat.
- **Serve a dish** from the stove. Serving is free.
- **Stoke the fire:** throw a card away and get 1 Heat. You can do this once in every turn.
- **Open a sauce.**

Cards that you do not play stay in your hand. You can hold on to a card for the right moment,
but it takes the place of a new one. Stoking means that no card is ever useless.

### Their turn

The guests act from left to right. Every guest has two signs over its head. The first one says
what it does now, and the second one says what it does after that. When a guest has acted, the
second sign moves up and a new one appears behind it.

The numbers on the signs are the damage that really arrives. Nothing is hidden.

## The stove

A dish is a card that goes on a burner. A cook starts with 2 burners and can have up to 4.

A dish has three states: **raw**, **done** and **burnt**. It is raw when you put it on. After
one or two turns it is done, and some turns later it burns. The card says what the dish does in
each state. Done is much better than any other card for the same Heat. Raw is a weak card. Burnt
is the price for waiting too long, and sometimes it is what you want.

Because guests show two moves, you can put a soup on now for the blow that comes next turn. That
is the heart of the game.

A few dishes have **portions**. You can serve them more than once, and what is left keeps cooking.

## Beat a guest or feed it

Every guest has health, and most of them have **hunger**. When its health is gone, it is beaten.
When its hunger is gone, it is full. Both ways it leaves, and the fight ends when nobody is left.

- Block stops damage. It does not stop food.
- When a guest takes health from you, it was a bite, and its hunger goes down by the same amount.
- A guest with half of its health or less is **humble**, and food counts double for it.
- A full guest leaves a tip.
- Pots, knives and machines do not eat. Food that you throw at them still deals half as damage.

The two bars do not add up, so a dinner first and a beating after it win nothing. The other way
round it works: beat a guest until it is humble, and then serve. So for every guest there are three
ways, and you decide which one is the shortest.

After 15 turns, the guests lose their patience and get angrier in every turn. No fight lasts
forever.

## Seasoning

Cards have no better version of themselves. They have room for one **spice**. The same spice
does something else on every card, and the player decides what goes where. Salt makes the numbers
bigger. Sugar makes a card cheaper. Thyme keeps a dish from burning.

## The four cooks

Every cook has one thing that nobody else has.

- **Berta** has **Edge**. Every hit deals that much more damage, and every hit takes 1 Edge away.
  She decides whether to spend it on one big cut or on many small ones.
- **Moss** has **finds**: small free cards from the forest. Some of them are mushrooms, and at the
  start of a run nobody knows which mushroom does what. Moss tries them and remembers.
- **Luc** builds a **cake**, layer by layer. Every layer counts more, the higher it sits. When a
  guest hurts him, the top layer falls down.
- **Olli** piles up **plates**. He throws them or washes them. At ten plates the pile falls, and
  it falls on everybody.

## The house

The house is a deck, too. Every floor has its own deck of rooms, and you can look at it at any
time. In every hour the house deals three doors. You open one, and the other two go back into the
deck. After seven hours the bell rings for dinner, and the boss of the floor is waiting.

| Room | What happens |
| --- | --- |
| **Guests** | A fight. The door says who is inside |
| **Big appetite** | A hard fight. The winner gets a tool |
| **Small stove** | Eat and heal, or season a card |
| **Crumb's corner** | A shop |
| **Pantry** | One of three things to take |
| **Covered dish** | A story with a decision |

A room that you did not take can come back. A room that you took is gone. So you know what is
still in the house, but not when it shows up.

After a fight you take one of three cards, or you **eat** and heal a little. A small deck is a
good deck, and eating makes it easier to say no.

The first hour of a floor is always a light fight, and the last hour before dinner always shows a
small stove, as long as the floor has one left. So nobody starts a floor with bad luck, and nobody
goes to a boss without a chance to heal.

## Tools and sauces

A **tool** works by itself for the rest of the run. A **sauce** works once, and three fit into
the apron. Tools that only add a number are boring, so most of them change what is worth doing.

## Two endings

The boss of the last floor is the Hearth, the fire that nobody turned off. You can put it out, or
you can feed it. Both end the run as a win, and they are two different endings.

## More than one night

- **Cooks** come one after the other: the second one after any run, the third one when somebody
  reaches the Kitchen, and the last one in the Dining Hall. So the first evening always ends with
  something new.
- **Stars** make the house harder, one rule at a time. A win with a cook opens the next star for
  this cook. There are five, and nobody has to take them.
- **The dish of the day** is the same run for everybody. Only the first try counts, because the
  second one knows what is behind the doors.

## Principles

- **Text and rule are one table.** The game writes the text of a card from the same data that the
  rules carry out. They cannot disagree.
- **The rules know no browser.** The same seed and the same choices give the same run, in a test,
  in the bot and on a phone.
- **Every rule fits into one sentence.** If it needs two, it is two rules or none.
- **Losing teaches something.** The end of a run says what beat you and how close it was.
- **One thumb is enough.** Everything works with a tap, a mouse, a keyboard or a controller.
