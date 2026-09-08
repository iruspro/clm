//! SQLite implementations of the domain's repository traits, one per aggregate.
//!
//! Each borrows a [`Connection`](rusqlite::Connection) rather than owning one,
//! so several can work on the same handle — which is what lets a service that
//! touches two aggregates keep them in one database.

pub mod account;
pub mod account_group;
pub mod entry;
