# clm — Command Line Money

**clm** is a double-entry ledger you drive from the terminal.

Every amount that leaves one account arrives in another, and clm refuses to
store an entry until the two sides agree — currency by currency, with no
exchange rate invented in between. The books balance by construction, and the
summary says so on every screen.

```
┏━━━━━━━━━━━━━━━━━━━━━━━━━ Command Line Money ━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
┃ <   route://home/accounts                                              ┃
┃┌ Parameters ──────────────────────────────────────────────────────────┐┃
┃│  View        Summary                                                 │┃
┃│                                                                      │┃
┃│  New account                                                         │┃
┃│  New group                                                           │┃
┃│  Home                                                                │┃
┃└──────────────────────────────────────────────────────────────────────┘┃
┃┌ Summary ─────────────────────────────────────────────────────────────┐┃
┃│EUR                                                   debits = credits│┃
┃│  Assets                                                    €24,294.00│┃
┃│  Liabilities                                              €188,765.00│┃
┃│  Net worth                                               -€164,471.00│┃
┃│  Income                                                     €7,025.00│┃
┃│  Expenses                                                   €1,806.00│┃
┃│  Result                                                     €5,219.00│┃
┃│                                                                      │┃
┃│USD                                                   debits = credits│┃
┃│  Assets                                                    $29,000.00│┃
┃│  Net worth                                                 $28,535.01│┃
┃└──────────────────────────────────────────────────────────────────────┘┃
┃J/K splits · j/k move · h/l change · Enter open · g group · H back      ┃
┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛
```

## Installation

You need a **stable Rust** toolchain and a **C compiler** — SQLite is compiled
in, so no system library is required, but `cc` has to be on the path.

```sh
git clone <repository-url>
cd clm
cargo build --release
```

The binary lands at `target/release/clm`.

## Quick start

```sh
# Open (or create) a ledger. Missing files are created and migrated.
cargo run --release

# Or name one:
cargo run --release -- my-ledger.db
```

`clm --help` lists the arguments. Inside, choose **Help** from the menu: it
explains double entry from scratch and lists every key.

### Try it with the sample ledger

The repository ships a small but complete set of books — eight groups, 26
accounts across all five kinds, three currencies, and twenty balanced entries:

```sh
cargo run --release -- demo.db        # create and migrate it, then quit with q
sqlite3 demo.db < .scripts/seed.sql   # fill it in
cargo run --release -- demo.db        # and look around
```

The seed is plain SQL and re-runnable — it clears the ledger first, so it is
safe to reset to a known state at any time.

## Keys

Case matters: `J` is not `j`.

| Key | Does |
| --- | --- |
| `q` | Quit |
| `H` / `L` | Back / forward through the pages you opened |
| `j` / `k` | Move down / up inside the focused split |
| `J` / `K` | Move between splits |
| `h` / `l` | Change the value under the cursor |
| `Enter` | Open it, or start typing into it |
| `s` | Save |
| `Esc` | Undo what you typed |

Screens add their own: `a` records an entry or adds a posting, `x` drops a
posting, `t` flips a posting between debit and credit, `D` deletes an entry,
`g` opens an account's group, `m` / `r` move an account out of a group. The
line at the bottom of every screen lists the ones that apply there.

## What it does

- **Double-entry accounting.** Five account kinds — asset, liability, equity,
  income, expense — each with a normal balance side. An entry is a dated set of
  postings that must net to zero.
- **Multi-currency.** EUR, USD, RUB, UAH and BTC, each balanced independently.
  Amounts are integer minor units, so totals are exact; BTC keeps its eight
  decimals. No exchange rates yet — see the roadmap.
- **Accounts and groups.** Create, rename, describe; gather accounts into
  groups and move them between groups.
- **Journal.** Record, correct and delete entries; see the debits and credits
  of any entry laid out as a T.
- **Statements.** Every entry that touched one account, in that account's own
  terms — owing €500 reads as `€500`, not `-€500`.
- **Summary.** Net worth and result per currency, plus a standing check that
  each currency's debits still equal its credits.
- **Filtering.** By kind, by group, over all time or one year or one month;
  sorted by balance, name or how busy the account is.
- **Local storage.** One SQLite file, migrated on open. Nothing leaves it.

## Architecture

A Cargo workspace of two crates on Rust edition 2024.

**[`tea`](tea)** is a small Elm Architecture runtime over
[ratatui](https://ratatui.rs), written for this project and knowing nothing
about accounting. A program gives it a model, and it runs the loop:

- Three threads, joined by `std::sync::mpsc` channels — the render/event loop,
  a terminal poller that turns key presses and ticks into events, and one
  worker that owns the database handle.
- `update` returns a **`Cmd`**: a description of work, not the work itself. The
  runtime carries it out — feeding messages back round, handing blocking jobs
  (boxed `FnOnce(&mut Ctx) -> Option<Msg> + Send`) to the worker, or moving the
  window. So a database read never blocks a keystroke, and because the one
  worker owns the connection, SQLite access is serialised without a lock.
- Browser-like chrome: a location bar, and a back/forward history.

**[`clm`](clm)** is the application, in clean-architecture layers with
dependencies pointing inward:

```
app ──► application ─────────────► domain
             │                       ▲
             └─► infrastructure ─────┘
```

The domain is pure — no I/O, no SQL, no ratatui — and states its rules in the
type system rather than in checks scattered about (*parse, don't validate*):

| Type | Guarantees |
| --- | --- |
| `Money` | An amount in one currency, as `i64` minor units. Never a float. |
| `Name` | Non-empty and trimmed. |
| `Magnitude` | A posting's size, strictly positive — direction lives in `Side`. |
| `BalancedPostings` | At least two postings, netting to zero **per currency**. |

Because an entity takes only validated parts, its constructor cannot fail.
Repository *traits* live in the domain; the only place allowed to implement
them is `application::infrastructure`, which does so over SQLite with
[sea-query](https://github.com/SeaQL/sea-query) building the statements.

Enum discriminants are part of the stored format, so they are written out
explicitly, encoded by a named method, and decoded by searching an `ALL`
constant rather than matching with a `_` arm — a wildcard would silently
swallow a newly added variant.

Full API documentation: `cargo doc --workspace --no-deps --open`.

## Development

78 tests, and CI running rustfmt, clippy (warnings denied), the test suite on
stable and beta, a docs build with broken intra-doc links denied, and a weekly
`cargo audit`.

```sh
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo +nightly fmt --all --check      # nightly: the import rules are unstable
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the toolchain, the git hooks, and
the project layout in full.

## Status

Working, and in active development. The ledger, the accounts, the journal and
the summary all do what this page says; the list below is what is not there yet.

### Next

- [ ] Exchange rates, so cross-currency entries can balance against each other
- [ ] Import / export (CSV)
- [ ] A configuration file, and a default ledger path
- [ ] Budgets and spending limits
- [ ] Charts and richer statistics

### Later

- [ ] Investment assets and portfolio tracking with profit/loss
- [ ] Split bills and debts between people
- [ ] Sync between devices

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
