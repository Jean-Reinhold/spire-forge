------------------------------ MODULE Carnage ------------------------------
(***************************************************************************)
(* Every way through the game: the pages, the rooms of the house, and what *)
(* the browser keeps. A fight is a single step here, and its end is left   *)
(* open, so the properties hold for every fight.                           *)
(*                                                                         *)
(* Names in brackets are the functions that a rule stands for, in          *)
(* crates/carnage-web/src/flow.rs and crates/carnage-core/src/run.         *)
(***************************************************************************)
EXTENDS Naturals, Sequences

CONSTANTS
    Hours,       \* hours before dinner, on every floor but the last one
    Slots,       \* sauces that fit into the apron
    MostRuns,    \* runs that the player starts
    Repaired     \* the rules that changed because of this model, by name

VARIABLES
    pages,     \* the pages on top of the game, the visible one last
    run,       \* the run in memory
    saved,     \* the run in the storage of the browser
    looked,    \* the cook that the player looked at last
    held,      \* the player holds a sauce, outside of a fight
    past,      \* the runs that are over, latest first
    count      \* the runs that were started

vars == <<pages, run, saved, looked, held, past, count>>

(***************************************************************************)
(* Runs.                                                                   *)
(***************************************************************************)
Cooks == {"berta", "moss", "luc", "olli"}
DishCook == "luc"          \* the dish of today, the same for everybody
Hearth == 4                \* the last floor

NewRun(id, cook, day) ==                                       \* [Run::new]
    [id |-> id, cook |-> cook,
     day |-> day,          \* this is the first try of today's dish
     floor |-> 1, hour |-> 1,
     stage |-> "lunch",    \* "lunch", "doors", "fight", "loot", "stove",
                           \* "shop", "pantry", "story", "told" or "over"
     rank |-> "none",      \* of the guests: "normal", "big" or "boss"
     left |-> {},          \* what still lies there, or what a story is about
     asks |-> FALSE,       \* the cook has to choose a card of the deck
     apron |-> 0,          \* sauces
     won |-> "no",         \* or "beaten" or "fed"
     lost |-> FALSE]       \* a sauce was lost without a word

NoRun == [NewRun(0, "berta", FALSE) EXCEPT !.stage = "none"]

IsOver == run.stage = "over"
InRun == run.stage \notin {"none", "over"}
HoursOf(floor) == IF floor = Hearth THEN 1 ELSE Hours

(* The house deals doors. After the last hour there is only dinner. [deal] *)
Deal(r) ==
    [r EXCEPT !.stage = "doors", !.rank = "none", !.left = {}, !.asks = FALSE]

NextHour(r) == Deal([r EXCEPT !.hour = @ + 1])                 \* [next_hour]
NextFloor(r) == Deal([r EXCEPT !.floor = @ + 1, !.hour = 1])  \* [next_floor]

Fight(r, rank) ==                                            \* [start_fight]
    [r EXCEPT !.stage = "fight", !.rank = rank, !.left = {}]

(* What lies on the table after a fight.                        [roll_loot] *)
Loot(r) ==
    [r EXCEPT !.stage = "loot",
              !.left = {"card", "sauce", "spice"}
                       \cup (IF r.rank = "normal" THEN {} ELSE {"tool"})]

(* Two sauces at once. Somebody pays for one that does not fit.            *)
(*                                                    [get_sauce_or_coins] *)
TwoSauces(r) ==
    LET free == Slots - r.apron
        in == IF free < 2 THEN free ELSE 2 IN
    [r EXCEPT !.apron = @ + in, !.lost = @ \/ (in < 2 /\ "apron" \notin Repaired)]

(* What an answer does. The player reads it before the run goes on.        *)
(*                                                       [choose_in_story] *)
Told(r, left) == [r EXCEPT !.stage = "told", !.left = left]

(* After the card was chosen.                                   [after_pick] *)
Picked(r) ==
    LET done == [r EXCEPT !.asks = FALSE] IN
    CASE r.stage = "lunch" -> Deal(r)
      [] r.stage = "pantry" -> NextHour(r)
      [] r.stage = "loot" -> [done EXCEPT !.left = @ \ {"spice"}]
      [] r.stage = "stove" -> [done EXCEPT !.left = {}]
      [] OTHER -> done

(* The gift of the Mother and the end of a story cannot be put back.       *)
(*                                                            [can_cancel] *)
CanCancel(r) == r.asks /\ r.stage \notin {"lunch", "told"}

Ended(r, won) ==                                   \* [give_up, leave_table]
    [r EXCEPT !.stage = "over", !.rank = "none", !.left = {}, !.asks = FALSE,
              !.apron = 0, !.won = won]

(* Writes a run that is over into the book.             [Progress::finish] *)
Close(list, r) ==
    <<[id |-> r.id, day |-> r.day, floor |-> r.floor, won |-> r.won]>> \o list

Max(set) == CHOOSE most \in set : \A each \in set : most >= each

Deepest == Max({1, run.floor, saved.floor} \cup {past[i].floor : i \in 1..Len(past)})

IsReady(cook) ==                                               \* [is_locked]
    CASE cook = "berta" -> TRUE
      [] cook = "moss" -> past # <<>>
      [] cook = "luc" -> Deepest >= 2
      [] cook = "olli" -> Deepest >= 3

(***************************************************************************)
(* What the player sees.                                                   *)
(***************************************************************************)
Shown ==                                                         \* [content]
    IF pages # <<>> THEN pages[Len(pages)]
    ELSE IF run.stage = "none" THEN "title"
    ELSE IF run.asks THEN "pick"
    ELSE run.stage

(* The bar at the top is on every page of a run. In a fight, the sauces    *)
(* belong to the table.                                          [run_bar] *)
Bar ==
    {"Open Deck", "Open House", "Open Menu"}
    \cup (IF run.stage = "fight" THEN {"Open Pile"} ELSE {})
    \cup (IF run.stage # "fight" /\ run.apron > (IF held THEN 1 ELSE 0)
          THEN {"Hold"} ELSE {})
    \cup (IF held THEN {"Drink", "PourAway", "Drop"} ELSE {})

(* The buttons of the room. "Trade" stands for all cards and tools that    *)
(* Crumb sells. They change nothing on the way, but whoever buys something *)
(* puts the sauce back.                                             [stage] *)
Room ==
    CASE run.asks -> {"PickCard"} \cup (IF CanCancel(run) THEN {"Cancel"} ELSE {})
      [] run.stage = "lunch" -> {"Gift", "GiftSauces", "GiftSpice"}
      [] run.stage = "doors" ->
            IF run.hour > HoursOf(run.floor) THEN {"DoorDinner"}
            ELSE IF run.floor = Hearth THEN {"DoorStove", "DoorShop", "DoorPantry"}
            ELSE IF run.hour = 1 THEN {"DoorGuests"}
            ELSE {"DoorGuests", "DoorBig", "DoorStove", "DoorShop", "DoorPantry",
                  "DoorStory"}
      [] run.stage = "fight" -> {}
      [] run.stage = "loot" ->
            {"GoOn"}
            \cup (IF "card" \in run.left THEN {"TakeCard", "Eat"} ELSE {})
            \cup (IF "tool" \in run.left THEN {"TakeTool"} ELSE {})
            \cup (IF "spice" \in run.left THEN {"TakeSpice"} ELSE {})
            \cup (IF "sauce" \in run.left /\ run.apron < Slots THEN {"TakeSauce"} ELSE {})
      [] run.stage = "stove" ->
            {"GoOn"} \cup (IF "fire" \in run.left THEN {"Rest", "Season"} ELSE {})
      [] run.stage = "shop" ->
            {"GoOn", "Trade", "BuySpice", "BuyRemoval"}
            \cup (IF run.apron < Slots THEN {"BuySauce"} ELSE {})
      [] run.stage = "pantry" -> {"TakeThing", "TakeSauces", "TakeSpice"}
      [] run.stage = "story" ->
            {"Answer"} \cup (IF "lift" \in run.left THEN {"AnswerSauces", "AnswerCard"}
                             ELSE {"AnswerSleeper"})
      [] run.stage = "told" -> {"GoOn"}

(* "Set" stands for the switches of the settings.                          *)
Buttons ==
    CASE Shown = "title" ->
            {"Open Cooks", "Open Book", "Open Help", "Open Settings"}
            \cup (IF "asked" \in Repaired THEN {"Open Dish"} ELSE {"Daily"})
            \cup (IF saved = NoRun THEN {} ELSE {"Continue"})
      [] Shown = "cooks" ->
            {"Back", "Look berta", "Look moss", "Look luc", "Look olli"}
            \cup (IF IsReady(looked) THEN {"Start"} ELSE {})
      [] Shown = "dish" -> {"Back", "Daily"}
      [] Shown = "settings" -> {"Back", "Set"}
      [] Shown = "book" -> {"Back", "Open Book"}
      [] Shown \in {"help", "deck", "pile", "house"} -> {"Back"}
      [] Shown = "menu" -> {"Back", "Open Help", "Open Settings", "Open Quit", "Leave"}
      [] Shown = "quit" -> {"Back", "GiveUp"}
      [] Shown = "over" -> {"Again", "Open Cooks", "Leave"}
      [] OTHER -> Bar \cup Room

(***************************************************************************)
(* What a button does.                                              [obey] *)
(***************************************************************************)
(* The dice decide which story is under the covered dish, and whether the  *)
(* sleeper wakes up.                                                       *)
Dice(button) ==
    CASE button = "DoorStory" -> {"lift", "sleeper"}
      [] button = "AnswerSleeper" -> {"calm", "fight"}
      [] OTHER -> {"none"}

Nothing == UNCHANGED vars

Open(page) ==                                                       \* [open]
    /\ pages' = IF Shown = page THEN pages ELSE Append(pages, page)
    /\ UNCHANGED <<run, saved, looked, held, past, count>>

Back ==                                                             \* [back]
    IF pages = <<>> THEN Nothing
    ELSE /\ pages' = SubSeq(pages, 1, Len(pages) - 1)
         /\ UNCHANGED <<run, saved, looked, held, past, count>>

(* Another run in memory, and no page on top. Without one, the title is    *)
(* there. The stored run stays.                                    [leave] *)
Bring(r, stack) == run' = r /\ pages' = stack /\ held' = FALSE

Leave == Bring(NoRun, <<>>) /\ UNCHANGED <<saved, looked, past, count>>

OpenCooks == Bring(NoRun, <<"cooks">>) /\ UNCHANGED <<saved, looked, past, count>>

Continue == Bring(saved, <<>>) /\ UNCHANGED <<saved, looked, past, count>> \* [go_on]

(* The browser remembers whom the player looked at.                        *)
Look(cook) ==
    /\ looked' = cook
    /\ UNCHANGED <<pages, run, saved, held, past, count>>

(* A run that waits in the storage ends here. It still counts.     [begin] *)
Begin(cook, day) ==
    /\ Bring(NewRun(count + 1, cook, day), <<>>)
    /\ saved' = run'
    /\ past' = IF saved = NoRun THEN past ELSE Close(past, Ended(saved, "no"))
    /\ count' = count + 1
    /\ UNCHANGED looked

(* Only the first try of a day counts as the dish of the day.              *)
Daily ==
    IF "day" \in Repaired /\ saved.day THEN Continue
    ELSE Begin(DishCook, \A i \in 1..Len(past) : ~past[i].day)

(* The run is over. The book has it, and the storage does not.      [keep] *)
Finish(r) ==
    /\ Bring(r, <<>>)
    /\ saved' = NoRun
    /\ past' = Close(past, r)
    /\ UNCHANGED <<looked, count>>

(* The run changes, and the browser stores it at once.            [choose] *)
Act(r) ==
    /\ run' = r /\ saved' = r /\ held' = FALSE
    /\ UNCHANGED <<pages, looked, past, count>>

Hold(is) ==
    /\ held' = is
    /\ UNCHANGED <<pages, run, saved, looked, past, count>>

After(button, dice) ==
    CASE button = "Gift" -> Deal(run)
      [] button = "GiftSauces" -> Deal(TwoSauces(run))
      [] button \in {"GiftSpice", "TakeSpice", "Season", "BuySpice", "BuyRemoval"} ->
            [run EXCEPT !.asks = TRUE]
      [] button = "PickCard" -> Picked(run)
      [] button = "Cancel" -> [run EXCEPT !.asks = FALSE]
      [] button = "DoorGuests" -> Fight(run, "normal")
      [] button = "DoorBig" -> Fight(run, "big")
      [] button = "DoorDinner" -> Fight(run, "boss")
      [] button = "DoorStove" -> [run EXCEPT !.stage = "stove", !.left = {"fire"}]
      [] button = "DoorShop" -> [run EXCEPT !.stage = "shop"]
      [] button = "DoorPantry" -> [run EXCEPT !.stage = "pantry"]
      [] button = "DoorStory" -> [run EXCEPT !.stage = "story", !.left = {dice}]
      [] button \in {"TakeCard", "Eat"} -> [run EXCEPT !.left = @ \ {"card"}]
      [] button = "TakeTool" -> [run EXCEPT !.left = @ \ {"tool"}]
      [] button = "TakeSauce" -> [run EXCEPT !.left = @ \ {"sauce"}, !.apron = @ + 1]
      [] button = "BuySauce" -> [run EXCEPT !.apron = @ + 1]
      [] button = "Rest" -> [run EXCEPT !.left = {}]
      [] button = "TakeThing" -> NextHour(run)
      [] button = "TakeSauces" -> NextHour(TwoSauces(run))
      [] button = "Answer" -> Told(run, {})
      [] button = "AnswerSauces" -> TwoSauces(Told(run, {}))
      [] button = "AnswerCard" -> [Told(run, {}) EXCEPT !.asks = TRUE]
      [] button = "AnswerSleeper" -> Told(run, IF dice = "fight" THEN {"fight"} ELSE {})
      [] button \in {"Drink", "PourAway"} -> [run EXCEPT !.apron = @ - 1]
      [] button = "GoOn" ->
            IF run.stage = "loot" /\ run.rank = "boss" THEN NextFloor(run)
            ELSE IF run.stage = "told" /\ "fight" \in run.left THEN Fight(run, "normal")
            ELSE NextHour(run)

Press(button, dice) ==
    CASE button = "Open Cooks" -> OpenCooks
      [] button = "Open Dish" -> Open("dish")
      [] button = "Open Book" -> Open("book")
      [] button = "Open Help" -> Open("help")
      [] button = "Open Settings" -> Open("settings")
      [] button = "Open Deck" -> Open("deck")
      [] button = "Open Pile" -> Open("pile")
      [] button = "Open House" -> Open("house")
      [] button = "Open Menu" -> Open("menu")
      [] button = "Open Quit" -> Open("quit")
      [] button = "Back" -> Back
      [] button = "Look berta" -> Look("berta")
      [] button = "Look moss" -> Look("moss")
      [] button = "Look luc" -> Look("luc")
      [] button = "Look olli" -> Look("olli")
      [] button = "Start" -> Begin(looked, FALSE)
      [] button = "Again" -> Begin(run.cook, FALSE)
      [] button = "Daily" -> Daily
      [] button = "Continue" -> Continue
      [] button = "Leave" -> Leave
      [] button = "GiveUp" -> Finish(Ended(run, "no"))
      [] button = "Hold" -> Hold(TRUE)
      [] button = "Drop" -> Hold(FALSE)
      [] button = "Set" -> Nothing
      [] button = "Trade" -> Hold(FALSE)
      [] OTHER -> Act(After(button, dice))

(* Escape, Circle and Options do what fits the page.             [way_out] *)
Key ==
    CASE pages = <<>> /\ held -> Hold(FALSE)
      [] pages = <<>> /\ InRun /\ CanCancel(run) -> Act([run EXCEPT !.asks = FALSE])
      [] pages = <<>> /\ InRun /\ ~CanCancel(run) -> Open("menu")
      [] OTHER -> Back

(***************************************************************************)
(* What the player does not decide.                                        *)
(***************************************************************************)
LastDinner == run.floor = Hearth /\ run.rank = "boss"

(* The last guest leaves, beaten or full.           [leave_table, roll_loot] *)
GuestsLeave(how) ==
    /\ Shown = "fight"
    /\ IF LastDinner THEN Finish(Ended(run, how)) ELSE Act(Loot(run))

CookFalls ==
    /\ Shown = "fight"
    /\ Finish(Ended(run, "no"))

(* The page is loaded again, at any time. Only the storage stays.  [start] *)
Reload == Leave

Init ==
    /\ pages = <<>> /\ run = NoRun /\ saved = NoRun
    /\ looked = "berta" /\ held = FALSE
    /\ past = <<>> /\ count = 0

Next ==
    \/ \E button \in Buttons : \E dice \in Dice(button) : Press(button, dice)
    \/ Key
    \/ \E how \in {"beaten", "fed"} : GuestsLeave(how)
    \/ CookFalls
    \/ Reload

Spec == Init /\ [][Next]_vars

(* The model looks no further than this.                                   *)
Bounds == count <= MostRuns

(***************************************************************************)
(* Properties. README.md explains them.                                    *)
(***************************************************************************)
Ids(list) == {list[i].id : i \in 1..Len(list)}

TypeOK ==
    /\ run.floor \in 1..Hearth /\ run.hour \in 1..(Hours + 1)
    /\ run.apron \in 0..Slots
    /\ run.cook \in Cooks /\ looked \in Cooks
    /\ held \in BOOLEAN /\ (held => InRun /\ run.stage # "fight" /\ run.apron > 0)

(* Two pages lie on top at most, and Back closes one after the other.      *)
PagesDoNotPileUp ==
    /\ Len(pages) <= 2
    /\ Len(pages) = 2 => pages[1] = "menu" /\ pages[2] \in {"help", "settings", "quit"}

(* These buttons change something that the model does not know, or they    *)
(* are chosen already.                                                     *)
Quiet ==
    {"Set", "Trade", "Look " \o looked}
    \cup (IF Shown = "book" THEN {"Open Book"} ELSE {})
    \cup (IF held THEN {"Hold"} ELSE {})

(* A button that is on the page changes something.                         *)
EveryButtonWorks ==
    \A button \in Buttons \ Quiet : \E dice \in Dice(button) :
        ENABLED <<Press(button, dice)>>_vars

(* Presses that lead to the title, without a keyboard.                     *)
Way ==
    LET below == IF run.stage = "none" THEN 0 ELSE IF IsOver THEN 1 ELSE 2 IN
    CASE pages = <<>> -> below
      [] Shown = "menu" -> 1
      [] Len(pages) = 2 -> 2
      [] OTHER -> 1 + below

HomeIsNear ==
    /\ Way <= 3
    /\ Shown = "title" <=> Way = 0
    /\ Way > 0 => \E button \in Buttons : ENABLED (Press(button, "none") /\ Way' = Way - 1)

(* In every room there is a button that leads on.                          *)
Where(r) == <<r.floor, r.hour, r.stage, r.asks>>
NobodyIsStuck ==
    (InRun /\ pages = <<>> /\ run.stage # "fight") =>
        \E button \in Room : \E dice \in Dice(button) :
            ENABLED (Press(button, dice) /\ Where(run') # Where(run))

(* Whenever the browser closes, the run is stored as it is.                *)
NothingIsUnsaved == InRun => saved = run

(* A run that was started waits in the storage or is in the book.          *)
NoRunIsLost == \A id \in 1..count : id \in Ids(past) \/ saved.id = id

ARunCountsOnce == \A i, k \in 1..Len(past) : i # k => past[i].id # past[k].id

(* A day has one dish, and only the first try of it is in the book.        *)
ADishCountsOnce ==
    \A i, k \in 1..Len(past) : past[i].day /\ past[k].day => i = k

NoSauceIsLost == ~run.lost

(* A run that waits only ends on a page that says so.                      *)
NoRunEndsUnasked == [][
    (saved # NoRun /\ past' # past) =>
        Shown \in {"cooks", "dish", "quit", "fight"}]_vars

(* The hours of a floor come one after the other, and nobody goes upstairs *)
(* before the boss has left.                                               *)
AllInOrder == [][
    (run'.id = run.id /\ <<run'.floor, run'.hour>> # <<run.floor, run.hour>>) =>
        \/ /\ run'.floor = run.floor
           /\ run'.hour = run.hour + 1
           /\ run.hour <= HoursOf(run.floor)
        \/ /\ run'.floor = run.floor + 1
           /\ run'.hour = 1
           /\ run.stage = "loot" /\ run.rank = "boss"]_vars

(* Only the last dinner wins the night.                                    *)
OnlyTheHearthWins ==
    \A i \in 1..Len(past) : past[i].won # "no" => past[i].floor = Hearth

(* "Go in again" sends in the same cook.                                   *)
AgainIsTheSame == [][(IsOver /\ run'.stage = "lunch") => run'.cook = run.cook]_vars

(* What is in the book stays there.                                        *)
TheBookOnlyGrows == [][
    \E new \in 0..Len(past') : SubSeq(past', new + 1, Len(past')) = past]_vars

=============================================================================
