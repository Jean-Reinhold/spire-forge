//! Plays runs and prints what happened.
//!
//! ```sh
//! cargo run --release --package carnage-bot -- --runs 20 --stars 0 --cook berta
//! ```

use std::collections::BTreeMap;

use carnage_bot::{Met, Report, play_many};
use carnage_core::content::cooks::CookId;
use carnage_core::content::guests::{Floor, Rank};
use carnage_core::fight::Exit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value =
        |name: &str| args.iter().position(|arg| arg == name).and_then(|place| args.get(place + 1));
    let number = |name: &str, usual: u64| {
        value(name).map_or(usual, |text| text.parse().expect("a number after the option"))
    };
    let cooks: Vec<CookId> = CookId::ALL
        .into_iter()
        .filter(|cook| {
            value("--cook").is_none_or(|name| cook.def().name.eq_ignore_ascii_case(name))
        })
        .collect();
    let start = std::time::Instant::now();
    let reports = play_many(&cooks, number("--stars", 0) as u8, number("--runs", 20));
    print_cooks(&cooks, &reports);
    print_floors(&reports);
    print_guests(&reports);
    println!("\n{} runs in {:.1} s", reports.len(), start.elapsed().as_secs_f32());
}

fn percent(part: usize, all: usize) -> f32 {
    if all == 0 { 0.0 } else { part as f32 * 100.0 / all as f32 }
}

fn average(numbers: impl Iterator<Item = f32>) -> f32 {
    let (sum, count) = numbers.fold((0.0, 0), |(sum, count), number| (sum + number, count + 1));
    if count == 0 { 0.0 } else { sum / count as f32 }
}

fn print_cooks(cooks: &[CookId], reports: &[Report]) {
    println!("cook    runs  wins   out  full  turns  cards  tools  done burnt");
    for cook in cooks {
        let own: Vec<&Report> = reports.iter().filter(|report| report.cook == *cook).collect();
        let of = |exit| own.iter().filter(|report| report.won == Some(exit)).count();
        println!(
            "{:7} {:4} {:4.0}% {:5} {:5} {:6.0} {:6.1} {:6.1} {:5.1} {:5.1}",
            cook.def().name,
            own.len(),
            percent(of(Exit::Beaten) + of(Exit::Full), own.len()),
            of(Exit::Beaten),
            of(Exit::Full),
            average(own.iter().map(|report| report.run.tally.turns as f32)),
            average(own.iter().map(|report| report.run.deck.len() as f32)),
            average(own.iter().map(|report| report.run.tools.len() as f32)),
            average(own.iter().map(|report| report.run.tally.done as f32)),
            average(own.iter().map(|report| report.run.tally.burnt as f32)),
        );
    }
}

/// Where runs end.
fn print_floors(reports: &[Report]) {
    println!("\nfloor            in   normal     big    boss");
    for floor in Floor::ALL {
        let inside = reports.iter().filter(|report| report.run.floor >= floor).count();
        let falls = |rank: Rank| {
            let lost = reports
                .iter()
                .filter_map(|report| report.met.last())
                .filter(|met| met.floor == floor && met.rank == rank && !met.won)
                .count();
            percent(lost, inside)
        };
        println!(
            "{:15} {:4} {:7.0}% {:6.0}% {:6.0}%",
            floor.name(),
            inside,
            falls(Rank::Normal),
            falls(Rank::Big),
            falls(Rank::Boss),
        );
    }
}

/// What every table costs.
fn print_guests(reports: &[Report]) {
    let mut tables: BTreeMap<(Floor, Rank, String), Vec<&Met>> = BTreeMap::new();
    for met in reports.iter().flat_map(|report| &report.met) {
        let names: Vec<&str> = met.guests.iter().map(|guest| guest.def().name).collect();
        tables.entry((met.floor, met.rank, names.join(", "))).or_default().push(met);
    }
    println!("\n{:42} met  lost  turns  full  falls", "table");
    for ((floor, _, names), met) in tables {
        let gone: usize = met.iter().map(|met| met.beaten + met.full).sum();
        println!(
            "{} {:40} {:3} {:5.1} {:6.1} {:4.0}% {:5.0}%",
            floor as u8 + 1,
            names,
            met.len(),
            average(met.iter().map(|met| met.lost as f32)),
            average(met.iter().map(|met| met.turns as f32)),
            percent(met.iter().map(|met| met.full).sum(), gone),
            percent(met.iter().filter(|met| !met.won).count(), met.len()),
        );
    }
}
