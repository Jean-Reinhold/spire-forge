//! Plays what happened at the table, one beat after the other. The run itself is always at its
//! newest state already, and only the picture is behind.

use std::collections::VecDeque;

use carnage_core::fight::{Beat, Event, Fight, Who};

/// How much faster everything goes in a hurry, and when the player presses something.
const HURRY: f32 = 2.1;
const IMPATIENT: f32 = 3.5;

#[derive(Default)]
pub struct Show {
    beats: VecDeque<Beat>,
    /// The table as the player sees it now.
    table: Option<Box<Fight>>,
    /// Seconds until the next beat.
    left: f32,
    /// The guests act in the beats that are left or in the one on screen.
    theirs: bool,
    impatient: bool,
}

/// Seconds that a player needs to see an event.
fn seconds(event: &Event) -> f32 {
    match event {
        Event::CookDown | Event::CookRises => 1.1,
        Event::Won => 0.75,
        Event::TierFalls(_) | Event::PileFell => 0.6,
        Event::GuestLeaves(..) => 0.5,
        Event::TurnBegins(_) | Event::TurnEnds => 0.42,
        Event::GuestActs(_) | Event::GuestComes(_) => 0.36,
        Event::Struck { to: Who::Cook, lost, .. } if *lost > 0 => 0.34,
        Event::Served { .. } | Event::Taken { .. } => 0.32,
        Event::Struck { .. } | Event::Fed(..) => 0.27,
        Event::Played { .. } | Event::Cooked(..) | Event::BurnerCold(_) => 0.24,
        Event::Moved { .. } | Event::Stoked(_) | Event::PutOn { .. } => 0.2,
        Event::Healed(..) | Event::GotBlock(..) | Event::Status(..) => 0.17,
        Event::LayerOn(_) | Event::LayerServed(_) | Event::LayerFell(_) | Event::Plates(_) => 0.17,
        _ => 0.03,
    }
}

fn is_theirs(event: &Event) -> bool {
    matches!(event, Event::TurnEnds | Event::GuestActs(_))
}

impl Show {
    pub fn add(&mut self, beats: Vec<Beat>) {
        self.theirs |= beats.iter().flat_map(|beat| &beat.events).any(is_theirs);
        self.beats.extend(beats);
    }

    /// The table of the current moment, or none when the player sees the newest state.
    pub fn table(&self) -> Option<&Fight> {
        self.table.as_deref()
    }

    /// The player has to wait, because it is not their turn.
    pub fn is_theirs(&self) -> bool {
        self.theirs
    }

    pub fn is_running(&self) -> bool {
        !self.beats.is_empty() || self.table.is_some()
    }

    /// Everything that is left goes quickly now.
    pub fn hurry(&mut self) {
        self.impatient = true;
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Goes on in time. The answer is what happens now, and `None` when nothing changes.
    /// After the last beat, it is an empty list.
    pub fn step(&mut self, dt: f32, fast: bool) -> Option<Vec<Event>> {
        if !self.is_running() {
            return None;
        }
        let speed = match (self.impatient, fast) {
            (true, _) => IMPATIENT,
            (false, true) => HURRY,
            (false, false) => 1.0,
        };
        self.left -= dt * speed;
        if self.left > 0.0 {
            return None;
        }
        let Some(beat) = self.beats.pop_front() else {
            self.clear();
            return Some(Vec::new());
        };
        let longest = beat.events.iter().map(seconds).fold(0.0, f32::max);
        // Many cards that move at once need a little longer.
        let moves = beat.events.iter().filter(|event| matches!(event, Event::Moved { .. })).count();
        self.left = longest + moves.saturating_sub(1).min(6) as f32 * 0.05;
        self.table = Some(beat.table);
        Some(beat.events)
    }
}

#[cfg(test)]
mod tests {
    use carnage_core::content::cards::CardId;
    use carnage_core::content::cooks::CookId;
    use carnage_core::content::guests::GuestId;
    use carnage_core::fight::{Act, DeckCard, Mushrooms, Setup};
    use carnage_core::rng::Rng;

    use super::*;

    fn fight() -> Fight {
        let mut rng = Rng::new(1);
        let setup = Setup {
            cook: CookId::Berta,
            health: 50,
            max: 50,
            deck: &[DeckCard::new(CardId::PotLid); 5],
            tools: &[],
            sauces: &[],
            guests: &[GuestId::OldPotato],
            mushrooms: Mushrooms::new(&mut rng),
            candle: false,
            stars: 0,
        };
        let mut fight = Fight::new(&setup, rng);
        fight.watch();
        fight
    }

    #[test]
    fn a_show_ends_and_then_the_player_sees_the_newest_state() {
        let mut fight = fight();
        let mut show = Show::default();
        fight.act(&Act::Play(0, None)).expect("a lid can be played");
        show.add(fight.take_beats());
        assert!(show.is_running() && !show.is_theirs());
        fight.act(&Act::EndTurn).expect("the turn ends");
        show.add(fight.take_beats());
        assert!(show.is_theirs());

        let mut last = None;
        for _ in 0..2_000 {
            if let Some(events) = show.step(0.05, false) {
                last = Some(events);
            }
            if !show.is_running() {
                break;
            }
            assert!(show.table().is_some());
        }
        assert_eq!(last, Some(Vec::new()));
        assert!(show.table().is_none() && !show.is_theirs());
        assert_eq!(show.step(1.0, false), None);
    }
}
