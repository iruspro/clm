//! The schema's table and column names, as [`sea_query`] identifiers.
//!
//! One enum per table, its `Table` variant naming the table itself and the rest
//! its columns. Queries are built from these rather than from string literals,
//! so a renamed column breaks the build instead of the query.

use sea_query::Iden;

/// The `account_group` table: a named container for accounts.
#[derive(Iden)]
pub enum AccountGroup {
    /// The table itself.
    Table,
    /// `id` — UUID v7, stored as a blob. Primary key.
    Id,
    /// `name` — non-empty, and unique across groups.
    Name,
    /// `description` — empty string when the group has none.
    Description,
}

/// The `account` table: one account in the chart of accounts.
#[derive(Iden)]
pub enum Account {
    /// The table itself.
    Table,
    /// `id` — UUID v7, stored as a blob. Primary key.
    Id,
    /// `name` — non-empty; not unique, since two groups may hold the same name.
    Name,
    /// `description` — empty string when the account has none.
    Description,
    /// `kind` — the [`AccountKind`](crate::domain::account::AccountKind)
    /// discriminant, constrained to `0..=4`.
    Kind,
    /// `currency` — the [`Currency`](crate::domain::money::Currency) discriminant.
    Currency,
    /// `account_group_id` — the group's `id`, or NULL when ungrouped.
    ///
    /// `ON DELETE SET NULL`: deleting a group ungroups its accounts rather than
    /// taking them with it.
    AccountGroupId,
}

/// The `journal_entry` table: one dated entry, whose postings live next door.
#[derive(Iden)]
pub enum JournalEntry {
    /// The table itself.
    Table,
    /// `id` — UUID v7, stored as a blob. Primary key.
    Id,
    /// `date` — ISO-8601 (`YYYY-MM-DD`), stored as text so it sorts lexically.
    Date,
    /// `description` — empty string when the entry has none.
    Description,
}

/// The `posting` table: one line of an entry, keyed by nothing of its own.
///
/// A posting has no identity apart from its entry, which is why there is no
/// `id` column and why an edit replaces an entry's postings wholesale.
#[derive(Iden)]
pub enum Posting {
    /// The table itself.
    Table,
    /// `journal_entry_id` — the entry this line belongs to.
    ///
    /// `ON DELETE CASCADE`: deleting an entry takes its postings with it.
    JournalEntryId,
    /// `account_id` — the account the line lands in, and the authority on its
    /// currency. `ON DELETE RESTRICT`: an account with postings cannot go.
    AccountId,
    /// `amount` — **signed** minor units: a debit is positive, a credit
    /// negative. Never zero. The currency is the account's.
    Amount,
}
