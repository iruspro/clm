//! Service: record a new journal entry in the ledger.

use thiserror::Error;
use time::Date;

use crate::domain::journal::{BalancedPostings, Entry, EntryRepository};
use crate::domain::{EntryId, RepoError};

/// Input for [`Service`].
pub struct Command {
    /// The day the entry happened, which need not be the day it is recorded.
    pub date: Date,
    /// What the entry says about itself, or an empty `String` for nothing.
    pub description: String,
    /// The lines it moves money between, already balanced by their type.
    pub postings: BalancedPostings,
}

/// Builds an [`Entry`] with a freshly generated id and stores it, returning
/// that id.
pub struct Service<ER> {
    entries: ER,
}

impl<ER> Service<ER>
where
    ER: EntryRepository,
{
    /// Takes the repository the service writes through.
    pub fn new(entries: ER) -> Self {
        Service { entries }
    }

    /// Records the entry and returns the id it was given.
    pub fn execute(&self, cmd: Command) -> Result<EntryId, ServiceError> {
        let id = EntryId::new();

        let entry = Entry::new(id, cmd.date, cmd.description, cmd.postings);
        self.entries.create(&entry)?;

        Ok(id)
    }
}

/// What can stop an entry being recorded.
#[derive(Error, Debug)]
pub enum ServiceError {
    /// A repository operation failed (not found or storage error).
    #[error("{0}")]
    Repo(#[from] RepoError),
}
