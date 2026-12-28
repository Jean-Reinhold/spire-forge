------------------------------- MODULE Paths -------------------------------
(***************************************************************************)
(* Prints the paths through À la Carnage: in every kind of situation, each *)
(* step that is possible there. scripts/model.sh makes the tree in         *)
(* paths.txt from them, and a test takes every step of it in the real game.*)
(***************************************************************************)
EXTENDS Carnage, TLC

VARIABLE step      \* the last step, by its name

(***************************************************************************)
(* Kinds. Two situations of one kind have the same buttons, and each of    *)
(* them does the same, so one of the two is enough for a test.             *)
(***************************************************************************)
KindOfHour(r) ==
    CASE r.hour > HoursOf(r.floor) -> "dinner"
      [] r.floor = Hearth -> "hearth"
      [] r.hour = 1 -> "first"
      [] r.hour = Hours -> "last"
      [] OTHER -> "plain"

(* What matters in the room where the cook is.                             *)
KindOfRoom ==
    CASE run.stage = "loot" ->
            <<run.rank, run.left, "sauce" \in run.left /\ run.apron = Slots, held,
              LastDinner>>
      [] run.stage \in {"shop", "pantry"} -> <<run.apron, held>>
      [] run.stage = "story" -> <<run.left, run.apron, held>>
      [] run.stage = "doors" -> <<KindOfHour(run), run.apron > 0, held>>
      [] run.stage = "fight" -> <<run.rank, run.floor = Hearth>>
      [] run.stage = "over" -> <<run.won, run.day, KindOfHour(run)>>
      [] OTHER -> <<run.left, held, run.day>>

(* One thread leads through the whole house, from fight to fight, and      *)
(* leaves everything on the table. It keeps the number of the hour. On the *)
(* last floor there is no fight before dinner, so it passes the stove.     *)
Thread ==
    IF /\ run.id = 1 /\ run.cook = "berta" /\ run.apron = 0 /\ ~run.asks
       /\ \/ run.stage \in {"doors", "fight"}
          \/ run.stage = "loot" /\ run.left = Loot(run).left
          \/ run.stage = "stove" /\ run.floor = Hearth
    THEN <<run.floor, run.hour>> ELSE <<>>

Tried == \E i \in 1..Len(past) : past[i].day
Ready == {cook \in Cooks : IsReady(cook)}

Kind ==
    CASE Shown = "title" ->
            <<"title", saved.stage, saved.asks, saved.day, Tried,
              IF saved = NoRun THEN looked ELSE "">>
      [] Shown = "cooks" -> <<"cooks", looked, Ready, saved = NoRun>>
      [] Shown = "dish" -> <<"dish", saved = NoRun, saved.day, Tried>>
      [] pages # <<>> ->
            <<"page", pages, run.stage, run.asks, run.day, held /\ run.stage = "doors">>
      [] OTHER -> <<run.stage, run.asks, KindOfRoom, Thread>>

(***************************************************************************)
(* What the test compares after every step: the page, the run, the run in  *)
(* the storage, and the book. It is the whole state but for the numbers of *)
(* the runs, so a step that goes wrong shows here, and not later.          *)
(***************************************************************************)
Word(word, is) == IF is THEN " " \o word ELSE ""

OfRun(r) ==
    r.cook \o " " \o ToString(r.floor) \o "/" \o ToString(r.hour) \o " " \o r.stage
    \o (IF r.asks THEN "?" ELSE "")
    \o Word(r.rank, r.rank # "none")
    \o Word("card", "card" \in r.left) \o Word("sauce", "sauce" \in r.left)
    \o Word("spice", "spice" \in r.left) \o Word("tool", "tool" \in r.left)
    \o Word("fire", "fire" \in r.left) \o Word("lift", "lift" \in r.left)
    \o Word("sleeper", "sleeper" \in r.left) \o Word("fight", "fight" \in r.left)
    \o " " \o (IF r.stage = "over" THEN r.won ELSE ToString(r.apron))
    \o Word("today", r.day)

Text ==
    Shown
    \o (IF run = NoRun THEN " " \o looked \o Word("locked", ~IsReady(looked)) ELSE "")
    \o Word("holding", held)
    \o " | " \o (IF run = NoRun THEN "-" ELSE OfRun(run))
    \o " | " \o (IF saved = NoRun THEN "-" ELSE IF saved = run THEN "same" ELSE OfRun(saved))
    \o " | " \o ToString(Len(past)) \o " over" \o Word("tried", Tried)

(* The fields of a record can come in any order. Here they have one, so    *)
(* that a situation has one name.                                          *)
Fields(r) ==
    <<r.id, r.cook, r.day, r.floor, r.hour, r.stage, r.rank,
      {<<thing>> : thing \in r.left}, r.asks, r.apron, r.won>>

Name ==
    ToString(<<pages, Fields(run), Fields(saved), looked, held, count,
               [i \in 1..Len(past) |-> <<past[i].id, past[i].day, past[i].floor, past[i].won>>]>>)

(* One line for a step: where it starts, its name, where it leads, and     *)
(* what the test sees there.                                               *)
Tell == PrintT("STEP @ " \o Name \o " @ " \o step' \o " @ " \o Name' \o " @ " \o Text')

PathsInit == Init /\ step = ""

(* What the dice say stands in brackets behind the button.                 *)
PathsNext == Bounds /\
    \/ \E button \in Buttons : \E dice \in Dice(button) :
        /\ Press(button, dice)
        /\ step' = button \o (IF dice = "none" THEN "" ELSE " (" \o dice \o ")")
    \/ Key /\ step' = "Escape"
    \/ GuestsLeave("beaten") /\ step' = "Guests leave (beaten)"
    \/ LastDinner /\ GuestsLeave("fed") /\ step' = "Guests leave (fed)"
    \/ CookFalls /\ step' = "Cook falls"
    \/ Reload /\ step' = "Reload"

PathsSpec == PathsInit /\ [][PathsNext]_<<vars, step>>

=============================================================================
