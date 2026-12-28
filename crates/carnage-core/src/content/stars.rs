//! How hard a run is. Maison Carnage had five stars, and it wants them back. Every star adds
//! one rule, and the rules of the stars before it stay.

pub const MOST_STARS: u8 = 5;

/// What a star adds.
pub fn text(star: u8) -> &'static str {
    match star {
        0 => "The house as it is.",
        1 => "Guests have an eighth more health and hunger.",
        2 => "Guests hit a tenth harder.",
        3 => "Between two floors, only half of your missing health comes back.",
        4 => "Big appetites and bosses sit down angry.",
        _ => "Somebody left two Soot in your deck.",
    }
}
