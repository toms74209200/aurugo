#![feature(iter_advance_by, try_trait_v2)]

mod asks;
mod chains;
mod checker;
mod helpers;
mod library;
mod listing;
mod program;
mod tally;
mod translation;
mod world;

use std::num::NonZero;
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};

use checker::Checker;
use helpers::MIRRORED;
use listing::{Listing, Set, USAGE};
use tally::{SHOWN, Tally};

const NUMBERS: &str = "(numbers: 0 for the start of the chain, 10, 20 and so on for each step, those that follow for what is inside it, 90 and up for what asks)";

fn compared(listing: Listing) -> Result<Tally, String> {
    let following = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
    let work = || -> Result<Tally, String> {
        let checker = Checker::new(listing)?;
        let units = checker.units();
        let taken = std::iter::from_fn(|| units.get(following.fetch_add(1, Ordering::Relaxed)));
        Ok(taken.fold(Tally::default(), |tally, node| {
            tally.and(checker.unit(node))
        }))
    };
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        let mut tallies = threads.into_iter().map(|thread| {
            thread
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        });
        tallies.try_fold(Tally::default(), |tally, other| Ok(tally.and(other?)))
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(listing) = Listing::parse(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let tally = match compared(listing) {
        Ok(tally) => tally,
        Err(error) => {
            eprintln!("chains: {error}");
            return ExitCode::from(2);
        }
    };
    println!(
        "{} chains accepted, {} refused",
        tally.accepted, tally.refused
    );
    println!(
        "{} uses compared, {} of them only with the Go that `next` of the chain has; {} differ from the library and are refused, {} do what the library does and are refused",
        tally.compared, tally.by_next, tally.rightly_refused, tally.refused_alike
    );
    println!(
        "{} uses refused and not compared, {} plain loops over a slice or a range and not compared",
        tally.refused_unseen, tally.plain_loops
    );
    let differences = tally.differences.into_iter();
    let differences = differences.map(|shown| {
        format!("Go gives other results or another order of calls than the library:\n{shown}\n  {NUMBERS}")
    });
    let refused = tally.refused_parts.into_iter();
    let refused = refused.filter(|(part, _)| !tally.accepted_parts.contains(part));
    let refused = refused.take(SHOWN).map(|(_, rust)| {
        format!("aurugo refuses every short chain with the last step or the use of this one, so nothing is compared for it:\n{rust}")
    });
    let unused = MIRRORED
        .iter()
        .filter(|(name, _)| !tally.helpers.contains(name));
    let unused = unused.map(|(name, _)| {
        format!("no accepted chain has the helper `{name}` that helpers.rs mirrors")
    });
    let unused = unused.filter(|_| matches!(listing.set, Set::All));
    let nothing = (tally.accepted == 0).then(|| "aurugo refuses every chain".to_string());
    let failures = nothing
        .into_iter()
        .chain(tally.unread)
        .chain(differences)
        .chain(refused)
        .chain(unused);
    let failures = failures.map(|failure| println!("FAIL {failure}")).count();
    match failures {
        0 => ExitCode::SUCCESS,
        1.. => ExitCode::FAILURE,
    }
}
