//! One module per use case that changes the ledger.
//!
//! Each holds the same three things: a `Command` carrying the input, a
//! `Service` that applies it through the domain's repository traits, and a
//! `ServiceError`. Reading is the business of [`views`](super::views) instead.

pub mod add_account;
pub mod add_account_group;
pub mod add_journal_entry;
pub mod delete_journal_entry;
pub mod edit_account;
pub mod edit_account_group;
pub mod edit_journal_entry;
pub mod move_account_to_group;
