# Reference

Every card, tool and guest of the game. This page is written by `cargo reference` from
the tables in [`crates/carnage-core/src/content`](../crates/carnage-core/src/content).
Do not change it by hand.

[Cooks](#cooks) · [Words](#words) · [Cards](#cards) · [Spices](#spices) ·
[Tools](#tools) · [Sauces](#sauces) · [Guests](#guests) · [Stars](#stars)

## Cooks

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Cook | Health | Starts with | Opens |
| --- | --- | --- | --- | --- |
| <img src="../assets/cooks/berta.svg" width="88" alt=""> | **Berta**, The Butcher<br>Sharpens her knife and decides whether one big cut or many small ones are better. | 70 | Leather Belt<br>4 × Kitchen Knife, 4 × Pot Lid, 1 × Whetstone, 1 × Sunday Roast | From the start. |
| <img src="../assets/cooks/moss.svg" width="88" alt=""> | **Moss**, The Forager<br>Finds small free cards. Some of them are mushrooms, and nobody knows them yet. | 66 | Rucksack<br>4 × Walking Stick, 4 × Thick Coat, 1 × Basket, 1 × Mushroom Soup | Finish one run, in any way. |
| <img src="../assets/cooks/luc.svg" width="88" alt=""> | **Luc**, The Pastry Chef<br>Builds a cake. The higher a layer sits, the more it does. A bite knocks one off. | 66 | Cake Board<br>4 × Rolling Pin, 4 × Flour Cloud, 1 × Sponge Cake, 1 × Cut the Cake | Reach the Kitchen. |
| <img src="../assets/cooks/olli.svg" width="88" alt=""> | **Olli**, The Dishwasher<br>Piles up plates to throw or wash them. At ten plates the pile falls on everybody. | 72 | Rubber Duck<br>4 × Wet Towel, 4 × Rubber Gloves, 1 × Stack Up, 1 × Frisbee | Reach the Dining Hall. |

## Words

| Word | What it means |
| --- | --- |
| **Heat** | Cards cost Heat. You have 3 in every turn, and the fire gives 1 more. |
| **Block** | Stops damage. Yours is gone when your next turn starts. |
| **Feed** | Takes hunger away. Block does not stop it. A guest that does not eat takes half of it as damage. |
| **Humble** | A guest that eats and has half of its health or less. Food counts double for it. |
| **Dish** | Goes on the stove. It is raw, then done, then burnt. Serving it is free, and you choose when. |
| **Portion** | How often you can serve a dish. What is left keeps cooking. A spice works with the last one. |
| **Habit** | Stays and works until the end of the fight. |
| **Toss** | Throw a card from your hand away. |
| **Used up** | The card is gone until the end of the fight. |
| **Mess** | A useless card that somebody put into your cards. It is gone after the fight. |
| **Edge** | Your next hit deals that much more damage. Every hit takes 1 Edge away. |
| **Anger** | Every hit deals that much more damage. |
| **Burning** | Loses that much health at the end of the turn. Then half of the fire goes out. |
| **Salted** | The next hit deals 3 more damage. Every hit takes 1 away. |
| **Limp** | Its next hit deals half the damage. Every hit takes 1 away. |
| **Stuck** | Does nothing this turn. Its plan waits. |
| **Lid** | The next hit does nothing. |
| **Crust** | Gives that much Block at the end of the turn. |
| **Warm** | Heals that much at the end of the turn. Then there is 1 less. |
| **Chilled** | That much less Heat next turn. |
| **Tangled** | Your next card costs 1 more. Every card takes 1 away. |
| **Foam** | That much of your Block stays when your turn starts. Then half of the foam is gone. |
| **Forage** | Brings that many random finds into your hand. |
| **Find** | A small free card from the forest. It is gone when you play it or toss it. |
| **Mushroom** | A find that nobody knows. Play it once, and you know for the rest of the run what it does. |
| **Cake** | Every layer counts 1 more for each layer below it. When a guest hurts you, the top layer falls off. |
| **Cut** | Serves the whole cake from the bottom to the top. Then it is gone. |
| **Sponge** | A layer. Feeds a guest 4. |
| **Cream** | A layer. Gives you 5 Block. |
| **Jam** | A layer. Hits a guest for 5 damage. |
| **Caramel** | A layer. Gives a guest 3 Burning. |
| **Candle** | A layer. Hits all guests for 3 damage. |
| **Plates** | Olli gets one whenever a dish is served. At 10 plates the pile falls, and everybody takes 1 damage for each plate, Olli too. |

## Cards

### Berta's cards

Sharpens her knife and decides whether one big cut or many small ones are better.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Card | Heat | Kind | What it does |
| --- | --- | --- | --- | --- |
| <img src="../assets/cards/kitchen-knife.svg" width="80" alt=""> | **Kitchen Knife**<br>Starting deck | 1 | Attack | Deal 7 damage. |
| <img src="../assets/cards/pot-lid.svg" width="80" alt=""> | **Pot Lid**<br>Starting deck | 1 | Trick | Get 6 Block. |
| <img src="../assets/cards/whetstone.svg" width="80" alt=""> | **Whetstone**<br>Starting deck | 0 | Trick | Get 2 Edge. |
| <img src="../assets/cards/sunday-roast.svg" width="80" alt=""> | **Sunday Roast**<br>Starting deck | 2 | Dish | 3 portions.<br>Raw: Deal 4 damage.<br>Done in 1: Deal 8 damage.<br>Burnt in 4: Deal 5 damage. |
| <img src="../assets/cards/flick-of-the-wrist.svg" width="80" alt=""> | **Flick of the Wrist**<br>Common | 0 | Attack | Deal 4 damage. |
| <img src="../assets/cards/chop-chop.svg" width="80" alt=""> | **Chop-Chop**<br>Common | 1 | Attack | Deal 4 damage twice. |
| <img src="../assets/cards/fillet.svg" width="80" alt=""> | **Fillet**<br>Common | 1 | Attack | Deal 8 damage. If you have 3 Edge or more, draw a card. |
| <img src="../assets/cards/dry-rub.svg" width="80" alt=""> | **Dry Rub**<br>Common | 1 | Attack | Deal 4 damage. Give a guest 3 Salted. |
| <img src="../assets/cards/hone.svg" width="80" alt=""> | **Hone**<br>Common | 1 | Trick | Get 3 Edge. Get 4 Block. |
| <img src="../assets/cards/thick-apron.svg" width="80" alt=""> | **Thick Apron**<br>Common | 1 | Trick | Get 5 Block, and 1 more for each Edge. |
| <img src="../assets/cards/pork-chop.svg" width="80" alt=""> | **Pork Chop**<br>Common | 1 | Dish | Raw: Deal 4 damage.<br>Done in 1: Deal 13 damage.<br>Burnt in 3: Give a guest 4 Burning. |
| <img src="../assets/cards/sausages.svg" width="80" alt=""> | **Sausages**<br>Common | 1 | Dish | 4 portions.<br>Raw: Deal 2 damage.<br>Done in 1: Deal 3 damage.<br>Burnt in 5: Deal 2 damage. |
| <img src="../assets/cards/bone-broth.svg" width="80" alt=""> | **Bone Broth**<br>Common | 1 | Dish | Raw: Get 4 Block.<br>Done in 2: Get 10 Block. Heal 3 health.<br>Burnt in 6: Get 6 Block. |
| <img src="../assets/cards/bone-saw.svg" width="80" alt=""> | **Bone Saw**<br>Uncommon | 2 | Attack | Deal 5 damage, 3 times. |
| <img src="../assets/cards/big-cleaver.svg" width="80" alt=""> | **The Big Cleaver**<br>Uncommon | 2 | Attack | Deal 14 damage. Edge counts twice. |
| <img src="../assets/cards/butterfly-cut.svg" width="80" alt=""> | **Butterfly Cut**<br>Uncommon | 1 | Attack | Deal 7 damage to all guests. |
| <img src="../assets/cards/clean-cut.svg" width="80" alt=""> | **Clean Cut**<br>Uncommon | 1 | Attack | Deal 6 damage, and 2 more for each Edge. Then all your Edge is gone. |
| <img src="../assets/cards/kitchen-twine.svg" width="80" alt=""> | **Kitchen Twine**<br>Uncommon | 1 | Trick | Give a guest 3 Limp. Get 4 Block. |
| <img src="../assets/cards/waste-nothing.svg" width="80" alt=""> | **Waste Nothing**<br>Uncommon | 1 | Trick | Toss up to 3 cards. Get 4 Block for each. |
| <img src="../assets/cards/prime-rib.svg" width="80" alt=""> | **Prime Rib**<br>Uncommon | 2 | Dish | Raw: Deal 7 damage.<br>Done in 2: Deal 26 damage.<br>Burnt in 4: Deal 12 damage. |
| <img src="../assets/cards/morning-hone.svg" width="80" alt=""> | **Morning Hone**<br>Uncommon | 1 | Habit | You get 1 Edge at the start of your turn. |
| <img src="../assets/cards/counter-service.svg" width="80" alt=""> | **Counter Service**<br>Uncommon | 1 | Habit | A guest that hits you takes 4 damage. |
| <img src="../assets/cards/lunch-rush.svg" width="80" alt=""> | **Lunch Rush**<br>Rare | 2 | Attack | Deal 5 damage once for each other card in your hand. |
| <img src="../assets/cards/last-cut.svg" width="80" alt=""> | **Last Cut**<br>Rare | 1 | Attack | Deal 12 damage. If a guest leaves, get 2 Heat and draw 2 cards. |
| <img src="../assets/cards/whole-hog.svg" width="80" alt=""> | **Whole Hog**<br>Rare | 3 | Dish | 3 portions.<br>Raw: Deal 4 damage to all guests.<br>Done in 2: Deal 10 damage to all guests.<br>Burnt in 5: Deal 6 damage to all guests. |
| <img src="../assets/cards/good-knife.svg" width="80" alt=""> | **The Good Knife**<br>Rare | 2 | Habit | The first 1 hits of every turn take no Edge away. |
| <img src="../assets/cards/forty-years.svg" width="80" alt=""> | **Forty Years**<br>Rare | 2 | Habit | Whenever you get Edge, you get 1 more. |

### Moss's cards

Finds small free cards. Some of them are mushrooms, and nobody knows them yet.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Card | Heat | Kind | What it does |
| --- | --- | --- | --- | --- |
| <img src="../assets/cards/walking-stick.svg" width="80" alt=""> | **Walking Stick**<br>Starting deck | 1 | Attack | Deal 7 damage. |
| <img src="../assets/cards/thick-coat.svg" width="80" alt=""> | **Thick Coat**<br>Starting deck | 1 | Trick | Get 6 Block. |
| <img src="../assets/cards/basket.svg" width="80" alt=""> | **Basket**<br>Starting deck | 1 | Trick | Forage 2. Get 3 Block. |
| <img src="../assets/cards/mushroom-soup.svg" width="80" alt=""> | **Mushroom Soup**<br>Starting deck | 1 | Dish | Raw: Feed a guest 3.<br>Done in 1: Feed a guest 9.<br>Burnt in 3: Get 4 Block. |
| <img src="../assets/cards/pinecone.svg" width="80" alt=""> | **Pinecone**<br>Common | 1 | Attack | Deal 6 damage. Forage 1. |
| <img src="../assets/cards/nettle-whip.svg" width="80" alt=""> | **Nettle Whip**<br>Common | 1 | Attack | Deal 4 damage. Give a guest 5 Burning. |
| <img src="../assets/cards/acorn-rain.svg" width="80" alt=""> | **Acorn Rain**<br>Common | 1 | Attack | Deal 3 damage to a random guest, 4 times. |
| <img src="../assets/cards/rummage.svg" width="80" alt=""> | **Rummage**<br>Common | 0 | Trick | Forage 1. |
| <img src="../assets/cards/under-the-leaves.svg" width="80" alt=""> | **Under the Leaves**<br>Common | 1 | Trick | Get 6 Block. Forage 1. |
| <img src="../assets/cards/trail-mix.svg" width="80" alt=""> | **Trail Mix**<br>Common | 1 | Trick | Feed a guest 4, and 2 more for each find in your hand. |
| <img src="../assets/cards/moss-bed.svg" width="80" alt=""> | **Moss Bed**<br>Common | 1 | Trick | Get 7 Block. Heal 1 health. |
| <img src="../assets/cards/follow-the-trail.svg" width="80" alt=""> | **Follow the Trail**<br>Common | 0 | Trick | Draw 2 cards. Toss a card. |
| <img src="../assets/cards/berry-crumble.svg" width="80" alt=""> | **Berry Crumble**<br>Common | 1 | Dish | Raw: Feed a guest 3.<br>Done in 1: Feed a guest 11.<br>Burnt in 2: Give all guests 3 Burning. |
| <img src="../assets/cards/big-basket.svg" width="80" alt=""> | **Big Basket**<br>Uncommon | 2 | Trick | Forage 4. |
| <img src="../assets/cards/sparks.svg" width="80" alt=""> | **Sparks**<br>Uncommon | 1 | Trick | Give all guests 5 Burning. |
| <img src="../assets/cards/compost.svg" width="80" alt=""> | **Compost**<br>Uncommon | 1 | Trick | Toss all finds in your hand. Get 5 Block for each. Draw a card. |
| <img src="../assets/cards/field-guide.svg" width="80" alt=""> | **Field Guide**<br>Uncommon | 0 | Trick | Learn what one mushroom does. Draw a card. Used up. |
| <img src="../assets/cards/wild-garlic.svg" width="80" alt=""> | **Wild Garlic**<br>Uncommon | 1 | Trick | Give all guests 1 Limp. Get 4 Block. |
| <img src="../assets/cards/forest-stew.svg" width="80" alt=""> | **Forest Stew**<br>Uncommon | 2 | Dish | Raw: Feed a guest 5.<br>Done in 2: Feed a guest 20.<br>Never burns. |
| <img src="../assets/cards/sharp-eyes.svg" width="80" alt=""> | **Sharp Eyes**<br>Uncommon | 1 | Habit | You forage 1 at the start of your turn. |
| <img src="../assets/cards/nettle-hedge.svg" width="80" alt=""> | **Nettle Hedge**<br>Uncommon | 1 | Habit | A guest that hits you gets 3 Burning. |
| <img src="../assets/cards/squirrel.svg" width="80" alt=""> | **Squirrel**<br>Uncommon | 1 | Habit | Whenever you use a find, a random guest takes 3 damage. |
| <img src="../assets/cards/beehive.svg" width="80" alt=""> | **Beehive**<br>Rare | 2 | Attack | Deal 4 damage to a random guest, 6 times. |
| <img src="../assets/cards/dry-summer.svg" width="80" alt=""> | **Dry Summer**<br>Rare | 1 | Trick | Double the Burning of all guests. Used up. |
| <img src="../assets/cards/full-basket.svg" width="80" alt=""> | **Full Basket**<br>Rare | 1 | Trick | Forage until your hand is full. Used up. |
| <img src="../assets/cards/truffle.svg" width="80" alt=""> | **Truffle**<br>Rare | 0 | Trick | Get 2 Heat. Draw a card. Get 10 coins. Used up. |
| <img src="../assets/cards/old-forest.svg" width="80" alt=""> | **Old Forest**<br>Rare | 2 | Habit | The numbers of your finds are 3 higher. |

### Luc's cards

Builds a cake. The higher a layer sits, the more it does. A bite knocks one off.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Card | Heat | Kind | What it does |
| --- | --- | --- | --- | --- |
| <img src="../assets/cards/rolling-pin.svg" width="80" alt=""> | **Rolling Pin**<br>Starting deck | 1 | Attack | Deal 7 damage. |
| <img src="../assets/cards/flour-cloud.svg" width="80" alt=""> | **Flour Cloud**<br>Starting deck | 1 | Trick | Get 6 Block. |
| <img src="../assets/cards/sponge-cake.svg" width="80" alt=""> | **Sponge Cake**<br>Starting deck | 1 | Trick | Put 2 layers of Sponge on your cake. Get 3 Block. |
| <img src="../assets/cards/cut-the-cake.svg" width="80" alt=""> | **Cut the Cake**<br>Starting deck | 1 | Trick | Cut your cake. Draw a card. |
| <img src="../assets/cards/raspberry-jam.svg" width="80" alt=""> | **Raspberry Jam**<br>Common | 1 | Attack | Put a layer of Jam on your cake. Deal 5 damage. |
| <img src="../assets/cards/whipped-cream.svg" width="80" alt=""> | **Whipped Cream**<br>Common | 1 | Trick | Put a layer of Cream on your cake. Get 5 Block. |
| <img src="../assets/cards/caramel.svg" width="80" alt=""> | **Caramel**<br>Common | 1 | Trick | Put a layer of Caramel on your cake. Give a guest 4 Burning. |
| <img src="../assets/cards/slice-of-cake.svg" width="80" alt=""> | **A Slice of Cake**<br>Common | 0 | Trick | Serve only the top layer of your cake. Draw a card. |
| <img src="../assets/cards/piping-bag.svg" width="80" alt=""> | **Piping Bag**<br>Common | 1 | Trick | Get 5 Block. Draw a card. |
| <img src="../assets/cards/macarons.svg" width="80" alt=""> | **Macarons**<br>Common | 1 | Trick | Feed a random guest 2, 3 times. |
| <img src="../assets/cards/cake-stand.svg" width="80" alt=""> | **Cake Stand**<br>Common | 1 | Trick | Get 8 Block. The cake loses no layers until your next turn. |
| <img src="../assets/cards/sugar-rush.svg" width="80" alt=""> | **Sugar Rush**<br>Common | 0 | Trick | Get 2 Heat. Get 1 Chilled. |
| <img src="../assets/cards/croissants.svg" width="80" alt=""> | **Croissants**<br>Common | 1 | Dish | Raw: Feed a guest 3.<br>Done in 1: Feed a guest 8. Get 4 Block.<br>Burnt in 2: Deal 6 damage. |
| <img src="../assets/cards/layer-cake.svg" width="80" alt=""> | **Layer Cake**<br>Uncommon | 2 | Trick | Put 4 random layers on your cake. |
| <img src="../assets/cards/frosting.svg" width="80" alt=""> | **Frosting**<br>Uncommon | 1 | Trick | Put the top layer on your cake twice more. |
| <img src="../assets/cards/taste-test.svg" width="80" alt=""> | **Taste Test**<br>Uncommon | 1 | Trick | Heal 1 health for each layer of your cake. Used up. |
| <img src="../assets/cards/sweet-talk.svg" width="80" alt=""> | **Sweet Talk**<br>Uncommon | 1 | Trick | Give a guest 2 Limp. Feed a guest 3. |
| <img src="../assets/cards/birthday-candles.svg" width="80" alt=""> | **Birthday Candles**<br>Uncommon | 1 | Trick | Put 2 layers of Candle on your cake. |
| <img src="../assets/cards/puff-pastry.svg" width="80" alt=""> | **Puff Pastry**<br>Uncommon | 1 | Dish | Raw: Feed a guest 2.<br>Done in 2: Feed a guest 17.<br>Burnt in 3: Put a Soot into your discard pile. |
| <img src="../assets/cards/steady-hands.svg" width="80" alt=""> | **Steady Hands**<br>Uncommon | 1 | Habit | The cake does not lose layers. |
| <img src="../assets/cards/proofing.svg" width="80" alt=""> | **Proofing**<br>Uncommon | 1 | Habit | At the start of your turn, the cake gets 1 layers of Sponge. |
| <img src="../assets/cards/sweet-tooth.svg" width="80" alt=""> | **Sweet Tooth**<br>Uncommon | 1 | Habit | Whenever you feed a guest, you get 3 Block. |
| <img src="../assets/cards/double-decker.svg" width="80" alt=""> | **Double Decker**<br>Rare | 2 | Trick | Put every layer of your cake on top of it once more. Used up. |
| <img src="../assets/cards/cake-for-everybody.svg" width="80" alt=""> | **Cake for Everybody**<br>Rare | 2 | Trick | Cut your cake. Everything that it does to a guest, it does to all of them. |
| <img src="../assets/cards/gold-leaf.svg" width="80" alt=""> | **Gold Leaf**<br>Rare | 1 | Trick | Cut your cake, but it stays whole. Used up. |
| <img src="../assets/cards/tall-order.svg" width="80" alt=""> | **Tall Order**<br>Rare | 1 | Trick | Get 3 Block for each layer of your cake. |
| <img src="../assets/cards/perfectionist.svg" width="80" alt=""> | **Perfectionist**<br>Rare | 2 | Habit | Every layer counts 1 more. |

### Olli's cards

Piles up plates to throw or wash them. At ten plates the pile falls on everybody.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Card | Heat | Kind | What it does |
| --- | --- | --- | --- | --- |
| <img src="../assets/cards/wet-towel.svg" width="80" alt=""> | **Wet Towel**<br>Starting deck | 1 | Attack | Deal 7 damage. |
| <img src="../assets/cards/frisbee.svg" width="80" alt=""> | **Frisbee**<br>Starting deck | 1 | Attack | Throw up to 3 plates. 5 damage for each. |
| <img src="../assets/cards/rubber-gloves.svg" width="80" alt=""> | **Rubber Gloves**<br>Starting deck | 1 | Trick | Get 6 Block. |
| <img src="../assets/cards/stack-up.svg" width="80" alt=""> | **Stack Up**<br>Starting deck | 0 | Trick | Get 3 plates. |
| <img src="../assets/cards/rattle.svg" width="80" alt=""> | **Rattle**<br>Common | 1 | Attack | Deal 6 damage. Get 2 plates. |
| <img src="../assets/cards/saucer.svg" width="80" alt=""> | **Saucer**<br>Common | 0 | Attack | Throw a plate. 7 damage for each. |
| <img src="../assets/cards/scrub-hard.svg" width="80" alt=""> | **Scrub Hard**<br>Common | 1 | Attack | Deal 9 damage. |
| <img src="../assets/cards/suds.svg" width="80" alt=""> | **Suds**<br>Common | 1 | Trick | Wash up to 3 plates. 4 Block for each. |
| <img src="../assets/cards/clear-the-table.svg" width="80" alt=""> | **Clear the Table**<br>Common | 1 | Trick | Get 6 Block. Get 2 plates. |
| <img src="../assets/cards/slippery-floor.svg" width="80" alt=""> | **Slippery Floor**<br>Common | 1 | Trick | Give all guests 1 Limp. Get 2 plates. |
| <img src="../assets/cards/hot-water.svg" width="80" alt=""> | **Hot Water**<br>Common | 1 | Trick | Draw 2 cards. Get a plate. |
| <img src="../assets/cards/leftover-pie.svg" width="80" alt=""> | **Leftover Pie**<br>Common | 1 | Dish | Raw: Feed a guest 3.<br>Done in 1: Feed a guest 8. Get a plate.<br>Burnt in 3: Deal 5 damage. |
| <img src="../assets/cards/staff-meal.svg" width="80" alt=""> | **Staff Meal**<br>Common | 1 | Dish | Raw: Get 3 Block.<br>Done in 2: Get 9 Block. Heal 3 health.<br>Burnt in 5: Get 4 Block. |
| <img src="../assets/cards/greasy-pan.svg" width="80" alt=""> | **Greasy Pan**<br>Uncommon | 2 | Attack | Deal 13 damage. Give a guest 6 Burning. |
| <img src="../assets/cards/let-it-fall.svg" width="80" alt=""> | **Let It Fall**<br>Uncommon | 2 | Attack | Drop all plates. All guests take 3 damage for each. |
| <img src="../assets/cards/tall-stack.svg" width="80" alt=""> | **Tall Stack**<br>Uncommon | 1 | Trick | Get 5 plates. Get 4 Block. |
| <img src="../assets/cards/soap-bubbles.svg" width="80" alt=""> | **Soap Bubbles**<br>Uncommon | 1 | Trick | Get 6 Block. Get 8 Foam. |
| <img src="../assets/cards/juggling.svg" width="80" alt=""> | **Juggling**<br>Uncommon | 1 | Trick | Draw 2 cards. If you have 5 plates or more, draw 4 cards instead. |
| <img src="../assets/cards/dish-rack.svg" width="80" alt=""> | **Dish Rack**<br>Uncommon | 1 | Habit | The pile holds 5 more plates. |
| <img src="../assets/cards/rinse-cycle.svg" width="80" alt=""> | **Rinse Cycle**<br>Uncommon | 1 | Habit | At the end of your turn, you wash up to 2 plates. 4 Block for each. |
| <img src="../assets/cards/clatter.svg" width="80" alt=""> | **Clatter**<br>Uncommon | 1 | Habit | Whenever you get a plate, a random guest takes 2 damage. |
| <img src="../assets/cards/long-shift.svg" width="80" alt=""> | **Long Shift**<br>Uncommon | 1 | Habit | Whenever you serve a dish, you get 2 more plates. |
| <img src="../assets/cards/broken-china.svg" width="80" alt=""> | **Broken China**<br>Rare | 2 | Attack | Throw all plates at random guests. 6 damage for each. |
| <img src="../assets/cards/full-sink.svg" width="80" alt=""> | **Full Sink**<br>Rare | 1 | Trick | Get 2 Block for each plate. |
| <img src="../assets/cards/five-minutes.svg" width="80" alt=""> | **Five Minutes Off**<br>Rare | 0 | Trick | Get 1 Heat. If you have 6 plates or more, get 3 Heat instead. Used up. |
| <img src="../assets/cards/unbreakable.svg" width="80" alt=""> | **Unbreakable**<br>Rare | 2 | Habit | When the pile falls, it does not fall on you. |
| <img src="../assets/cards/conveyor-belt.svg" width="80" alt=""> | **Conveyor Belt**<br>Rare | 2 | Habit | Whenever you play a card, you get 1 plates. |

### The pantry

Every cook can find these.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Card | Heat | Kind | What it does |
| --- | --- | --- | --- | --- |
| <img src="../assets/cards/butter-knife.svg" width="80" alt=""> | **Butter Knife**<br>Common | 0 | Attack | Deal 3 damage. Get 3 Block. |
| <img src="../assets/cards/clean-plate.svg" width="80" alt=""> | **Clean Plate**<br>Common | 1 | Trick | Get 6 Block. Everything bad on you goes away. |
| <img src="../assets/cards/peace-offering.svg" width="80" alt=""> | **Peace Offering**<br>Common | 1 | Trick | Feed a guest 8. Used up. |
| <img src="../assets/cards/boiled-egg.svg" width="80" alt=""> | **Boiled Egg**<br>Common | 0 | Dish | Raw: Feed a guest 1.<br>Done in 1: Feed a guest 5.<br>Burnt in 3: Deal 4 damage. |
| <img src="../assets/cards/frozen-pizza.svg" width="80" alt=""> | **Frozen Pizza**<br>Common | 1 | Dish | Raw: Deal 5 damage.<br>Done in 2: Feed a guest 8. Deal 8 damage.<br>Burnt in 4: Deal 10 damage. |
| <img src="../assets/cards/food-fight.svg" width="80" alt=""> | **Food Fight**<br>Uncommon | 2 | Attack | Deal 5 damage to a random guest, 4 times. |
| <img src="../assets/cards/high-flame.svg" width="80" alt=""> | **High Flame**<br>Uncommon | 0 | Trick | Everything on the stove cooks 1 turn. |
| <img src="../assets/cards/order-up.svg" width="80" alt=""> | **Order Up**<br>Uncommon | 1 | Trick | Every raw dish on the stove is done. |
| <img src="../assets/cards/strong-coffee.svg" width="80" alt=""> | **Strong Coffee**<br>Uncommon | 0 | Trick | Get 2 Heat. Used up. |
| <img src="../assets/cards/rice-cooker.svg" width="80" alt=""> | **Rice Cooker**<br>Uncommon | 1 | Dish | Raw: Get 4 Block.<br>Done in 2: Get 14 Block.<br>Never burns. |
| <img src="../assets/cards/low-flame.svg" width="80" alt=""> | **Low Flame**<br>Uncommon | 1 | Habit | Dishes need 2 turns longer to burn. |
| <img src="../assets/cards/extra-burner.svg" width="80" alt=""> | **Extra Burner**<br>Uncommon | 1 | Habit | You have 1 more burner. |
| <img src="../assets/cards/banquet.svg" width="80" alt=""> | **Banquet**<br>Rare | 3 | Dish | Raw: Feed all guests 4.<br>Done in 2: Feed all guests 15. Get 15 Block.<br>Burnt in 4: Get 8 Block. |
| <img src="../assets/cards/house-special.svg" width="80" alt=""> | **House Special**<br>Rare | 2 | Habit | Whenever you serve a dish that is done, you draw 1 cards. |
| <img src="../assets/cards/long-arms.svg" width="80" alt=""> | **Long Arms**<br>Rare | 2 | Habit | You draw until you hold 1 more cards. |
| <img src="../assets/cards/slow-cooker.svg" width="80" alt=""> | **Slow Cooker**<br>Rare | 1 | Habit | At the end of your turn, every dish on the stove gives 3 Block. |
| <img src="../assets/cards/silver-spoon.svg" width="80" alt=""> | **Silver Spoon**<br>From cards and stories | 0 | Attack | Deal 4 damage. Feed a guest 3. |
| <img src="../assets/cards/mothers-bread.svg" width="80" alt=""> | **Mother's Bread**<br>From cards and stories | 1 | Dish | Raw: Heal 2 health.<br>Done in 1: Heal 7 health.<br>Never burns.<br>Used up. |

### Finds

Small free cards from the forest. Moss brings most of them.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Card | Heat | Kind | What it does |
| --- | --- | --- | --- | --- |
| <img src="../assets/cards/hazelnut.svg" width="80" alt=""> | **Hazelnut**<br>From cards and stories | 0 | Find | Deal 6 damage. |
| <img src="../assets/cards/blackberry.svg" width="80" alt=""> | **Blackberry**<br>From cards and stories | 0 | Find | Feed a guest 4. |
| <img src="../assets/cards/nettle.svg" width="80" alt=""> | **Nettle**<br>From cards and stories | 0 | Find | Give a guest 4 Burning. |
| <img src="../assets/cards/dock-leaf.svg" width="80" alt=""> | **Dock Leaf**<br>From cards and stories | 0 | Find | Get 5 Block. |
| <img src="../assets/cards/red-cap.svg" width="80" alt=""> | **Red Cap**<br>From cards and stories | 0 | Find | Nobody knows what this mushroom does. Try it. |
| <img src="../assets/cards/blue-frill.svg" width="80" alt=""> | **Blue Frill**<br>From cards and stories | 0 | Find | Nobody knows what this mushroom does. Try it. |
| <img src="../assets/cards/gold-bell.svg" width="80" alt=""> | **Gold Bell**<br>From cards and stories | 0 | Find | Nobody knows what this mushroom does. Try it. |
| <img src="../assets/cards/black-horn.svg" width="80" alt=""> | **Black Horn**<br>From cards and stories | 0 | Find | Nobody knows what this mushroom does. Try it. |

Every night, each of these belongs to another mushroom:

- Get 2 Heat.
- Draw 2 cards.
- Get 9 Block.
- Lose 3 health. Once you know it, you give it to a guest instead: Deal 10 damage.

### Messes

Guests put them into your cards. The fire takes them, and after the fight they are gone.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Card | Heat | Kind | What it does |
| --- | --- | --- | --- | --- |
| <img src="../assets/cards/stink.svg" width="80" alt=""> | **Stink**<br>From cards and stories | 1 | Mess | Used up. |
| <img src="../assets/cards/soot.svg" width="80" alt=""> | **Soot**<br>From cards and stories | – | Mess | Used up. |
| <img src="../assets/cards/splinter.svg" width="80" alt=""> | **Splinter**<br>From cards and stories | 0 | Mess | Lose 2 health. At the end of your turn in your hand: Lose 1 health. Used up. |
| <img src="../assets/cards/grease.svg" width="80" alt=""> | **Grease**<br>From cards and stories | 0 | Mess | Get 1 Tangled. Used up. |

## Spices

A card has room for one, and it stays there for the rest of the run.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Spice | What it does on a card |
| --- | --- | --- |
| <img src="../assets/spices/salt.svg" width="40" alt=""> | **Salt** | Damage, food and Block are 40% higher. |
| <img src="../assets/spices/sugar.svg" width="40" alt=""> | **Sugar** | Costs 1 Heat less. |
| <img src="../assets/spices/chili.svg" width="40" alt=""> | **Chili** | Also gives a guest 3 Burning. |
| <img src="../assets/spices/butter.svg" width="40" alt=""> | **Butter** | Also gives you 3 Block. |
| <img src="../assets/spices/cinnamon.svg" width="40" alt=""> | **Cinnamon** | Also draws a card. |
| <img src="../assets/spices/garlic.svg" width="40" alt=""> | **Garlic** | Also gives a guest 1 Limp. |
| <img src="../assets/spices/yeast.svg" width="40" alt=""> | **Yeast** | Damage, food and Block grow by 2 with every use in a fight. |
| <img src="../assets/spices/vinegar.svg" width="40" alt=""> | **Vinegar** | Is in your first hand of every fight, and is free the first time. |
| <img src="../assets/spices/thyme.svg" width="40" alt=""> | **Thyme** | Never burns, and is done one turn earlier if that is possible. |

## Tools

They work by themselves for the rest of the run.

### From home

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Tool | What it does |
| --- | --- | --- |
| <img src="../assets/tools/leather-belt.svg" width="40" alt=""> | **Leather Belt** | You start every fight with 2 Edge. |
| <img src="../assets/tools/rucksack.svg" width="40" alt=""> | **Rucksack** | You start every fight with a find. |
| <img src="../assets/tools/cake-board.svg" width="40" alt=""> | **Cake Board** | You start every fight with a layer of Sponge. |
| <img src="../assets/tools/rubber-duck.svg" width="40" alt=""> | **Rubber Duck** | You start every fight with 8 Foam. |

### Common

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Tool | What it does |
| --- | --- | --- |
| <img src="../assets/tools/tea-towel.svg" width="40" alt=""> | **Tea Towel** | You start every fight with 7 Block. |
| <img src="../assets/tools/matchbox.svg" width="40" alt=""> | **Matchbox** | You have 1 more Heat in the first turn of every fight. |
| <img src="../assets/tools/salt-shaker.svg" width="40" alt=""> | **Salt Shaker** | Every guest starts a fight with 2 Salted. |
| <img src="../assets/tools/fire-poker.svg" width="40" alt=""> | **Fire Poker** | When you stoke the fire, you get 4 Block. |
| <img src="../assets/tools/bread-basket.svg" width="40" alt=""> | **Bread Basket** | When a guest leaves full, you heal 3 health. |
| <img src="../assets/tools/tip-jar.svg" width="40" alt=""> | **Tip Jar** | You get 8 more coins after every fight. |
| <img src="../assets/tools/paper-hat.svg" width="40" alt=""> | **Paper Hat** | Your maximum health goes up by 8. |
| <img src="../assets/tools/loyalty-card.svg" width="40" alt=""> | **Loyalty Card** | Everything in Crumb's corner costs a quarter less. |
| <img src="../assets/tools/oven-glove.svg" width="40" alt=""> | **Oven Glove** | The first bite of every fight takes 6 less. |
| <img src="../assets/tools/dessert-spoon.svg" width="40" alt=""> | **Dessert Spoon** | When you eat after a fight, you heal 4 more health. |
| <img src="../assets/tools/cork-board.svg" width="40" alt=""> | **Cork Board** | You draw 2 more cards in the first turn of every fight. |
| <img src="../assets/tools/fridge-magnet.svg" width="40" alt=""> | **Fridge Magnet** | Attacks that cost 0 deal 3 more damage. |
| <img src="../assets/tools/pepper-mill.svg" width="40" alt=""> | **Pepper Mill** | When you serve a burnt dish, every guest gets 3 Burning. |

### Uncommon

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Tool | What it does |
| --- | --- | --- |
| <img src="../assets/tools/trivet.svg" width="40" alt=""> | **Trivet** | You have 1 more burner. |
| <img src="../assets/tools/bellows.svg" width="40" alt=""> | **Bellows** | You can stoke the fire twice in every turn. |
| <img src="../assets/tools/thermometer.svg" width="40" alt=""> | **Thermometer** | Your dishes need 1 turn longer to burn. |
| <img src="../assets/tools/recipe-box.svg" width="40" alt=""> | **Recipe Box** | The first dish of every fight costs 0. |
| <img src="../assets/tools/dinner-bell.svg" width="40" alt=""> | **Dinner Bell** | When a guest leaves, you get 1 Heat and draw a card. |
| <img src="../assets/tools/egg-timer.svg" width="40" alt=""> | **Egg Timer** | In the third turn of every fight, everything on the stove is done. |
| <img src="../assets/tools/fire-blanket.svg" width="40" alt=""> | **Fire Blanket** | When a dish burns, you get 7 Block. |
| <img src="../assets/tools/doggy-bag.svg" width="40" alt=""> | **Doggy Bag** | The first dish that you serve done in a fight goes back into your hand. |
| <img src="../assets/tools/reading-glasses.svg" width="40" alt=""> | **Reading Glasses** | After a fight, you choose from 4 cards. |
| <img src="../assets/tools/chili-string.svg" width="40" alt=""> | **Chili String** | When you play a habit, every guest gets 4 Burning. |
| <img src="../assets/tools/step-stool.svg" width="40" alt=""> | **Step Stool** | When you end your turn with 3 cards or more in your hand, you get 6 Block. |
| <img src="../assets/tools/big-ladle.svg" width="40" alt=""> | **Big Ladle** | Everything that feeds a guest feeds it 1 more. |

### Rare

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Tool | What it does |
| --- | --- | --- |
| <img src="../assets/tools/pilot-light.svg" width="40" alt=""> | **Pilot Light** | When you serve a dish that is done, the next dish of this turn costs 0. |
| <img src="../assets/tools/master-key.svg" width="40" alt=""> | **Master Key** | The house deals four doors. |
| <img src="../assets/tools/second-apron.svg" width="40" alt=""> | **Second Apron** | You can carry 2 more sauces. |
| <img src="../assets/tools/candle-stub.svg" width="40" alt=""> | **Candle Stub** | Once in a run, when you would fall, you rise with 25 health. |
| <img src="../assets/tools/cast-iron-pan.svg" width="40" alt=""> | **Cast-Iron Pan** | The first attack of every turn deals 5 more damage. |
| <img src="../assets/tools/silver-cloche.svg" width="40" alt=""> | **Silver Cloche** | The first dish that you serve done in a fight works twice. |
| <img src="../assets/tools/wool-socks.svg" width="40" alt=""> | **Wool Socks** | You start every fight with 3 Warm. |
| <img src="../assets/tools/old-cookbook.svg" width="40" alt=""> | **Old Cookbook** | Cards that you take after a fight come with a spice. |

### Left behind by bosses

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Tool | What it does |
| --- | --- | --- |
| <img src="../assets/tools/big-stove.svg" width="40" alt=""> | **The Big Stove** | You have 1 more Heat in every turn. You cannot stoke the fire. |
| <img src="../assets/tools/open-kitchen.svg" width="40" alt=""> | **Open Kitchen** | You have 1 more Heat in every turn. Guests start every fight with 1 Anger. |
| <img src="../assets/tools/long-table.svg" width="40" alt=""> | **The Long Table** | You have 2 more burners. You draw until you hold 4 cards. |
| <img src="../assets/tools/serving-hatch.svg" width="40" alt=""> | **Serving Hatch** | You draw until you hold 6 cards. Guests start every fight with 2 Anger. |
| <img src="../assets/tools/golden-fork.svg" width="40" alt=""> | **Golden Fork** | You have 1 more Heat in every turn. You cannot eat after a fight. |
| <img src="../assets/tools/cash-register.svg" width="40" alt=""> | **Cash Register** | You have 1 more Heat in every turn. Guests leave no coins. |
| <img src="../assets/tools/old-chimney.svg" width="40" alt=""> | **Old Chimney** | You have 1 more Heat in every turn. Every fight starts with 2 Soot in your draw pile. |

## Sauces

They work once and cost no Heat. Three fit into the apron.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Sauce | Rarity | What it does |
| --- | --- | --- | --- |
| <img src="../assets/sauces/hot-sauce.svg" width="40" alt=""> | **Hot Sauce** | Common | Deal 12 damage to all guests. |
| <img src="../assets/sauces/gravy.svg" width="40" alt=""> | **Gravy** | Common | Heal 14 health. |
| <img src="../assets/sauces/ketchup.svg" width="40" alt=""> | **Ketchup** | Common | Get 16 Block. |
| <img src="../assets/sauces/mustard.svg" width="40" alt=""> | **Mustard** | Common | Get 7 Edge. |
| <img src="../assets/sauces/honey.svg" width="40" alt=""> | **Honey** | Common | Feed a guest 14. |
| <img src="../assets/sauces/vinaigrette.svg" width="40" alt=""> | **Vinaigrette** | Common | Give a guest 6 Salted. |
| <img src="../assets/sauces/soy-sauce.svg" width="40" alt=""> | **Soy Sauce** | Common | Draw 3 cards. |
| <img src="../assets/sauces/double-espresso.svg" width="40" alt=""> | **Double Espresso** | Common | Get 3 Heat. |
| <img src="../assets/sauces/bechamel.svg" width="40" alt=""> | **Béchamel** | Uncommon | Every raw dish on the stove is done. |
| <img src="../assets/sauces/pesto.svg" width="40" alt=""> | **Pesto** | Uncommon | Take 2 cards from your discard pile into your hand. |
| <img src="../assets/sauces/toffee.svg" width="40" alt=""> | **Toffee** | Uncommon | Give a guest 1 Stuck. |
| <img src="../assets/sauces/lemon-juice.svg" width="40" alt=""> | **Lemon Juice** | Uncommon | Everything bad on you goes away. Get 1 Lid. |
| <img src="../assets/sauces/chili-oil.svg" width="40" alt=""> | **Chili Oil** | Uncommon | Give all guests 10 Burning. |
| <img src="../assets/sauces/chicken-stock.svg" width="40" alt=""> | **Chicken Stock** | Rare | Get 6 Warm. |
| <img src="../assets/sauces/house-sauce.svg" width="40" alt=""> | **House Sauce** | Rare | Get 3 Anger. |

## Guests

A guest leaves when its health or its hunger is gone. The numbers are for a night without
stars, and the damage is what arrives without Block.

### The Cellar

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Guest | Health | Hunger | What it does |
| --- | --- | --- | --- | --- |
| <img src="../assets/guests/aspic.svg" width="96" alt=""> | **Aspic** | 37 to 42 | 24 | One hit takes 8 health at most.<br>**Wobble:** Hits for 9.<br>**Quiver:** Hits for 5. Gets 7 Block.<br>**Carrot first:** Hits for 13. |
| <img src="../assets/guests/dill.svg" width="96" alt=""> | **Dill** | 21 to 24 | 14 | Gets 3 Anger when another guest leaves.<br>**Crunch:** Hits for 7.<br>**Brine:** Hits for 4. Gives you 2 Salted. |
| <img src="../assets/guests/will.svg" width="96" alt=""> | **Will** | 21 to 24 | 14 | Gets 3 Anger when another guest leaves.<br>**Crunch:** Hits for 7.<br>**Close the jar:** Gives all guests 5 Block. |
| <img src="../assets/guests/old-potato.svg" width="96" alt=""> | **Old Potato** | 44 to 48 | 26 | Its hits deal 4 more damage while a dish is on your stove.<br>**Roll:** Hits for 9.<br>**Stare:** Gets 6 Block. Gives you 1 Limp.<br>**Roll back:** Hits for 5 × 2. |
| <img src="../assets/guests/cellar-mouse.svg" width="96" alt=""> | **Cellar Mouse** | 18 to 21 | 12 | **Nibble:** Hits for 4 × 2.<br>**Help itself:** Takes the first dish from your stove and eats it.<br>**Pardon me:** Hits for 7. |
| <img src="../assets/guests/old-cheese.svg" width="96" alt=""> | **Old Cheese** | 33 to 37 | 22 | **Air out:** Puts 2 Stink into your discard pile.<br>**Roll:** Hits for 11.<br>**Blue side up:** Hits for 7. Gives you 1 Limp. |
| <img src="../assets/guests/shrimp.svg" width="96" alt=""> | **Shrimp** | 11 to 14 | 9 | **Pinch:** Hits for 5.<br>**Curl up:** Gets 5 Block.<br>**Flick:** Hits for 2 × 2. |
| <img src="../assets/guests/onion.svg" width="96" alt=""> | **Onion** | 30 to 34 | 22 | Sits down with 8 Block.<br>When its Block breaks, you get 2 Limp.<br>**Sting:** Hits for 10.<br>**Another layer:** Gets 10 Block.<br>**Roll:** Hits for 6. Gets 5 Block. |
| <img src="../assets/guests/cork.svg" width="96" alt=""> | **Cork** | 29 to 33 | Does not eat | **Fizz:** Gets 6 Block.<br>**Hiss:** Gets 6 Block. Gives you 1 Salted.<br>**Pop:** Hits for 21. |
| <img src="../assets/guests/mousetrap.svg" width="96" alt=""> | **The Mousetrap**<br>Big appetite | 52 to 56 | Does not eat | **Set the spring:** When you play an attack, it snaps and deals 12 damage to you. Gets 8 Block.<br>**Bait:** Hits for 8. Gives you 1 Limp.<br>**Snap shut:** Hits for 19. |
| <img src="../assets/guests/runaway-dough.svg" width="96" alt=""> | **Runaway Dough**<br>Big appetite | 51 to 55 | 48 | Gets 6 health at the end of its turn, and its maximum goes up.<br>**Spread:** Hits for 11.<br>**Stick:** Hits for 6. Gives you 2 Tangled.<br>**Fold over:** Hits for 17. |
| <img src="../assets/guests/stockpot.svg" width="96" alt=""> | **The Stockpot**<br>Boss | 138 | Does not eat | There are 1 things in the pot. A hit of 10 or more knocks one out.<br>**Into the pot:** Hits for 8. Puts 2 more things into the pot.<br>**Stir:** Gets 10 Block. Gives you 1 Limp. Puts another thing into the pot.<br>**Boil over:** Hits for 6. One hit for each thing in the pot. Then the pot is empty. |
| <img src="../assets/guests/barrel.svg" width="96" alt=""> | **The Barrel**<br>Boss | 130 | 104 | Gets 3 Anger at the end of its turn. 15 damage or 8 food in one turn let the pressure out.<br>**Drip:** Hits for 9.<br>**Slosh:** Hits for 5 × 2.<br>**Creak:** Gets 12 Block. Gives you 2 Salted.<br>**Pull the bung:** Hits for 16. |

### The Kitchen

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Guest | Health | Hunger | What it does |
| --- | --- | --- | --- | --- |
| <img src="../assets/guests/lobster.svg" width="96" alt=""> | **Lobster** | 62 to 68 | 42 | A hit below 7 damage deals only 1.<br>**Snip:** Hits for 16.<br>**Both claws:** Hits for 10 × 2.<br>**Into the corner:** Gets 13 Block. |
| <img src="../assets/guests/spaghetti.svg" width="96" alt=""> | **Spaghetti** | 51 to 57 | 37 | **Wrap:** Hits for 8. Gives you 3 Tangled.<br>**Whip:** Hits for 5 × 4.<br>**Slurp:** Hits for 18. |
| <img src="../assets/guests/hot-pan.svg" width="96" alt=""> | **Hot Pan** | 46 to 51 | Does not eat | **Sizzle:** Gives you 7 Burning.<br>**Swing:** Hits for 16.<br>**Spit:** Hits for 6 × 2. Gives you 2 Burning. |
| <img src="../assets/guests/whisk.svg" width="96" alt=""> | **Whisk** | 35 to 40 | Does not eat | **Whip:** Hits for 4 × 4.<br>**Stiff peaks:** Hits for 7. Gets 1 Anger. |
| <img src="../assets/guests/ladle.svg" width="96" alt=""> | **Ladle** | 40 to 44 | Does not eat | **A little more:** Gives all guests 1 Anger. Gets 6 Block.<br>**Cover:** Gives all guests 9 Block.<br>**Knock:** Hits for 12. |
| <img src="../assets/guests/blender.svg" width="96" alt=""> | **Blender** | 57 to 64 | Does not eat | **Speed one:** Hits for 7.<br>**Speed two:** Hits for 7 × 2.<br>**Speed three:** Hits for 7 × 4.<br>**Cool down:** Gets 12 Block. |
| <img src="../assets/guests/dumpling.svg" width="96" alt=""> | **Dumpling** | 22 to 26 | 16 | You cannot see its second sign.<br>**Bounce:** Hits for 8.<br>**Hot filling:** Hits for 4. Gives you 3 Burning.<br>**Fold:** Gets 7 Block. |
| <img src="../assets/guests/inspector.svg" width="96" alt=""> | **The Inspector** | 53 to 59 | 35 | **Take a note:** Hits for 10. Puts 1 Grease into your draw pile.<br>**Close a burner:** Your first warm burner is cold for 3 turns. Gets 8 Block.<br>**The fine:** Hits for 19. |
| <img src="../assets/guests/raw-egg.svg" width="96" alt=""> | **Raw Egg** | 26 to 31 | 20 | Breaks in 3 turns and deals 18 damage to you.<br>**Tremble:** Gets 6 Block.<br>**Roll:** Hits for 7. |
| <img src="../assets/guests/knife-block.svg" width="96" alt=""> | **The Knife Block**<br>Big appetite | 95 to 101 | Does not eat | **Two knives:** Hits for 8 × 2.<br>**Three knives:** Hits for 8 × 3.<br>**All that are left:** Hits for 8 × 4.<br>**Pick them up:** Gets 20 Block. Gets 1 Anger. |
| <img src="../assets/guests/grease-fire.svg" width="96" alt=""> | **Grease Fire**<br>Big appetite | 86 to 92 | Does not eat | Gets 2 Anger whenever you stoke the fire.<br>**Flare up:** Gives you 8 Burning.<br>**Lick:** Hits for 18.<br>**Spread:** Hits for 6 × 3. |
| <img src="../assets/guests/freezer.svg" width="96" alt=""> | **The Freezer**<br>Boss | 200 | Does not eat | **Cold air:** Hits for 12. All your burners are cold for 1 turn.<br>**Icicles:** Hits for 7 × 3.<br>**Leave the door open:** Gets 14 Block. Gives you 1 Chilled.<br>**Slam:** Hits for 26. |
| <img src="../assets/guests/espresso-machine.svg" width="96" alt=""> | **The Espresso Machine**<br>Boss | 174 | Does not eat | Moves twice in every second turn.<br>**Shot:** Hits for 12.<br>**Grind:** Gets 9 Block. Gets 1 Anger.<br>**Crema:** Hits for 5 × 3.<br>**Steam wand:** Gives you 6 Burning. |

### The Dining Hall

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Guest | Health | Hunger | What it does |
| --- | --- | --- | --- | --- |
| <img src="../assets/guests/souffle.svg" width="96" alt=""> | **Soufflé** | 101 to 110 | 53 | A hit of 25 or more makes it fall together. It loses half of its health.<br>**Rise:** Gets 10 Block. Gets 2 Anger.<br>**Puff:** Hits for 20.<br>**Lean over:** Hits for 9 × 3. |
| <img src="../assets/guests/custard.svg" width="96" alt=""> | **Custard** | 66 to 73 | 48 | Sits down with 34 Block.<br>Its Block stays.<br>**Jiggle:** Hits for 20.<br>**Burn the sugar:** Gets 15 Block.<br>**Sticky side:** Hits for 12. Gives you 2 Tangled. |
| <img src="../assets/guests/champagne.svg" width="96" alt=""> | **Champagne** | 55 to 62 | Does not eat | **Pour for everybody:** Gives all guests 2 Anger.<br>**Cork:** Hits for 20.<br>**Cheers:** Hits for 9. Heals 8 health of all guests. |
| <img src="../assets/guests/fork.svg" width="96" alt=""> | **Fork** | 42 to 46 | Does not eat | **Four points:** Hits for 5 × 4.<br>**Scrape:** Hits for 9. Gives you 2 Salted. |
| <img src="../assets/guests/knife.svg" width="96" alt=""> | **Knife** | 42 to 46 | Does not eat | **Carve:** Hits for 23.<br>**Polish:** Gets 8 Block. Gets 1 Anger. |
| <img src="../assets/guests/spoon.svg" width="96" alt=""> | **Spoon** | 46 to 51 | Does not eat | **Hold up:** Gives all guests 10 Block.<br>**Tap on the glass:** Hits for 10. Gives you 1 Limp. |
| <img src="../assets/guests/oyster.svg" width="96" alt=""> | **Oyster** | 59 to 66 | 42 | It is closed. Damage and food do nothing.<br>**Open up:** Opens.<br>**Squirt:** Hits for 16.<br>**Snap shut:** Hits for 24. It is closed. Damage and food do nothing. |
| <img src="../assets/guests/fondue.svg" width="96" alt=""> | **Fondue** | 92 to 99 | 51 | **Dip:** Hits for 13. The top 2 cards of your draw pile are used up.<br>**Pull strings:** Hits for 15. Gives you 2 Tangled.<br>**Bubble:** Gives you 10 Burning. |
| <img src="../assets/guests/waiter.svg" width="96" alt=""> | **The Waiter** | 70 to 77 | 46 | **May I take that?:** Hits for 10. Takes every raw dish from your stove.<br>**The bill:** Hits for 23.<br>**Bow:** Gets 10 Block. Gives you 2 Limp. |
| <img src="../assets/guests/profiterole.svg" width="96" alt=""> | **Profiterole** | 20 to 24 | 15 | **Bounce:** Hits for 9.<br>**Spill the cream:** Hits for 5. Heals 6 health of all guests. |
| <img src="../assets/guests/candelabra.svg" width="96" alt=""> | **The Candelabra**<br>Big appetite | 134 to 143 | Does not eat | Hits once for every candle. Every hit that hurts puts one of 5 out.<br>**Burn bright:** Hits for 7. One hit for each candle.<br>**Dripping wax:** Gives you 6 Burning. Gives you 2 Tangled.<br>**Light up:** Gets 14 Block. Lights 3 candles again. |
| <img src="../assets/guests/dessert-trolley.svg" width="96" alt=""> | **The Dessert Trolley**<br>Big appetite | 136 to 145 | Does not eat | **Roll in:** Brings another guest. Gets 8 Block.<br>**Bump:** Hits for 22.<br>**With cream:** Hits for 9. Gives all guests 1 Anger. |
| <img src="../assets/guests/critic.svg" width="96" alt=""> | **The Critic**<br>Boss | 252 | 143 | A dish that is done counts double. Any other dish gives it 2 Anger.<br>**Take a note:** Hits for 12. Gives you 2 Limp.<br>**One star:** Hits for 29.<br>**Three pages:** Hits for 8 × 4.<br>**Dab with the napkin:** Gets 20 Block. Gives you 3 Salted. |
| <img src="../assets/guests/wedding-cake.svg" width="96" alt=""> | **The Wedding Cake**<br>Boss | 54 | Does not eat | It has 5 tiers. When one falls, the next one wakes up.<br>**Raisins:** Hits for 11. Gets 12 Block.<br>**Very dense:** Hits for 22.<br>**Crumble:** Hits for 9 × 3.<br>**Ganache:** Hits for 12. Gives you 3 Tangled.<br>**Buttercream:** Gets 16 Block. Heals 8 health of all guests.<br>**Slide:** Hits for 20. Gives you 1 Limp.<br>**Sugar flowers:** Hits for 13. Puts 2 Splinter into your discard pile.<br>**Fondant:** Hits for 26.<br>**The first dance:** Hits for 7 × 5.<br>**The speech:** Gets 2 Anger. Gives you 3 Salted. |

### The Hearth

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Guest | Health | Hunger | What it does |
| --- | --- | --- | --- | --- |
| <img src="../assets/guests/hearth.svg" width="96" alt=""> | **The Hearth**<br>Boss | 320 | 190 | At the end of its turn, it burns the top 2 cards of your draw pile. They feed it.<br>**Embers:** Gives you 9 Burning. Puts 1 Soot into your draw pile.<br>**Roar:** Hits for 29.<br>**Sparks:** Hits for 6 × 4.<br>**Draught:** Gets 16 Block. Gets 2 Anger. |

## Stars

Whoever wins with a cook can go in with one star more. Every star adds a rule, and the
rules of the stars before it stay.

| Star | What it adds |
| ---: | --- |
| 1 | Guests have an eighth more health and hunger. |
| 2 | Guests hit a tenth harder. |
| 3 | Between two floors, only half of your missing health comes back. |
| 4 | Big appetites and bosses sit down angry. |
| 5 | Somebody left two Soot in your deck. |
