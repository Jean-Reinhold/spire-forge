//! Plays runs and prints what happened.
//!
//! ```sh
//! cargo run --release --package carnage-bot -- --runs 20 --stars 0 --cook berta
//! ```
//!
//! `--trace 7` prints one run as a text instead. `--guests` adds what every table costs, and
//! `--cards` adds how often runs with a card or a tool were won.

use std::collections::{BTreeMap, BTreeSet};

use carnage_bot::trace::trace;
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
    if let Some(seed) = value("--trace") {
        let seed = seed.parse().expect("a seed after --trace");
        for cook in cooks {
            println!("{}", trace(cook, number("--stars", 0) as u8, seed));
        }
        return;
    }
    let start = std::time::Instant::now();
    let reports = play_many(&cooks, number("--stars", 0) as u8, number("--runs", 20));
    print_cooks(&cooks, &reports);
    print_floors(&reports);
    print_falls(&cooks, &reports);
    if args.iter().any(|arg| arg == "--guests") {
        print_guests(&reports);
    }
    if args.iter().any(|arg| arg == "--cards") {
        print_things(&cooks, &reports);
    }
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

/// Who ends the runs of every cook.
fn print_falls(cooks: &[CookId], reports: &[Report]) {
    for cook in cooks {
        let mut falls: BTreeMap<(Floor, String), usize> = BTreeMap::new();
        let own = reports.iter().filter(|report| report.cook == *cook && report.won.is_none());
        for met in own.filter_map(|report| report.met.last()) {
            let names: Vec<&str> = met.guests.iter().map(|guest| guest.def().name).collect();
            *falls.entry((met.floor, names.join(", "))).or_default() += 1;
        }
        let mut falls: Vec<_> = falls.into_iter().collect();
        falls.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        let list: Vec<String> =
            falls.iter().take(8).map(|((_, names), count)| format!("{names} {count}")).collect();
        println!("\n{} falls to: {}", cook.def().name, list.join("; "));
    }
}

/// Win rates of the runs that ended with a card or a tool, next to all runs of the cook.
fn print_things(cooks: &[CookId], reports: &[Report]) {
    for cook in cooks {
        let own: Vec<&Report> = reports.iter().filter(|report| report.cook == *cook).collect();
        let all = percent(own.iter().filter(|report| report.won.is_some()).count(), own.len());
        let mut things: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for report in &own {
            let cards = report.run.deck.iter().map(|card| card.def().name);
            let tools = report.run.tools.iter().map(|tool| tool.def().name);
            let names: BTreeSet<&str> = cards.chain(tools).collect();
            for name in names {
                let (runs, wins) = things.entry(name).or_default();
                *runs += 1;
                *wins += usize::from(report.won.is_some());
            }
        }
        println!("\n{}: {all:.0}% of all runs", cook.def().name);
        let mut things: Vec<_> =
            things.into_iter().filter(|(_, (runs, _))| *runs * 25 >= own.len()).collect();
        things.sort_by(|one, two| percent(two.1.1, two.1.0).total_cmp(&percent(one.1.1, one.1.0)));
        for line in things.chunks(4) {
            let cells: Vec<String> = line
                .iter()
                .map(|(name, (runs, wins))| {
                    format!("{name:22} {runs:4} {:3.0}%", percent(*wins, *runs))
                })
                .collect();
            println!("  {}", cells.join("   "));
        }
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
