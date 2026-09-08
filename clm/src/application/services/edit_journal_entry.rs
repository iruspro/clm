//! Service: correct a journal entry — its date, its description, its postings.

use thiserror::Error;
use time::Date;

use crate::domain::journal::{BalancedPostings, EntryRepository};
use crate::domain::{EntryId, RepoError};

/// Input for [`Service`].
///
/// The postings replace the entry's own wholesale: a posting has no identity
/// apart from the entry it belongs to, so there is nothing to edit in place.
pub struct Command {
    /// The entry to correct.
    pub id: EntryId,
    /// The day it happened.
    pub date: Date,
    /// What it says about itself, or an empty `String` to clear it.
    pub description: String,
    /// The lines that replace its own, already balanced by their type.
    pub postings: BalancedPostings,
}

/// Loads an entry, applies the command to it, and stores it again.
pub struct Service<ER> {
    entries: ER,
}

impl<ER> Service<ER>
where
    ER: EntryRepository,
{
    /// Takes the repository the service reads and writes through.
    pub fn new(entries: ER) -> Self {
        Service { entries }
    }

    /// Applies the command to the stored entry.
    ///
    /// Read, modify, write — so an edit of an entry that is not there fails
    /// instead of recording a new one under the given id.
    pub fn execute(&self, cmd: Command) -> Result<(), ServiceError> {
        let mut entry = self.entries.read(cmd.id).map_err(|err| match err {
            RepoError::NotFound => ServiceError::NotFound,
            err => ServiceError::Repo(err),
        })?;

        entry.set_date(cmd.date);
        entry.set_description(cmd.description);
        entry.set_postings(cmd.postings);

        self.entries.update(&entry)?;

        Ok(())
    }
}

/// What can stop an entry being corrected.
#[derive(Error, Debug)]
pub enum ServiceError {
    /// No entry is stored under the id the command names.
    #[error("no entry with that id")]
    NotFound,
    /// A repository operation failed (not found or storage error).
    #[error("{0}")]
    Repo(#[from] RepoError),
}
