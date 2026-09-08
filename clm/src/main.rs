//! The binary: works out which ledger to open, then hands the app to the
//! [`tea`] runtime.

use std::time::Duration;

use clm::app::{App, Msg};
use clm::ctx::Ctx;
use color_eyre::eyre::Result;
use tea::browser::Program;

/// The ledger opened when none is named on the command line.
const DEFAULT_LEDGER: &str = "clm.db";

/// How often the runtime wakes up when nothing else has happened.
const TICK_RATE: Duration = Duration::from_millis(250);

/// What `--help` prints.
const USAGE: &str = "\
clm — Command Line Money, a double-entry ledger for the terminal.

Usage:
    clm [LEDGER]

Arguments:
    LEDGER      SQLite file to open, created and migrated if missing
                (default: clm.db)

Options:
    -h, --help  Print this message

Once inside, choose Help from the menu for the keys and the vocabulary.";

fn main() -> Result<()> {
    color_eyre::install()?;

    let Some(ledger) = ledger_path() else {
        // `--help` was asked for, and has been answered.
        return Ok(());
    };

    let ctx = Ctx::open(&ledger)?;
    let program = Program::new(
        App::start(),
        App::init,
        Msg::RequestedRoute,
        Msg::ChangedRoute,
    );

    // The runtime hands the terminal back before returning, so a failure here
    // is safe to report the ordinary way.
    tea::run("Command Line Money", ctx, program, TICK_RATE)?;

    Ok(())
}

/// The ledger to open: the first argument, or [`DEFAULT_LEDGER`].
///
/// Returns `None` when help was asked for and printed, leaving nothing to run.
fn ledger_path() -> Option<String> {
    match std::env::args().nth(1) {
        None => Some(String::from(DEFAULT_LEDGER)),
        Some(flag) if flag == "-h" || flag == "--help" => {
            println!("{USAGE}");
            None
        }
        Some(path) => Some(path),
    }
}
