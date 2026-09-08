//! Service: create a new group in the chart of accounts.

use thiserror::Error;

use crate::domain::account_group::{AccountGroup, AccountGroupRepository};
use crate::domain::{AccountGroupId, Name, RepoError};

/// Input for [`Service`].
#[derive(Debug)]
pub struct Command {
    /// The group's display name.
    pub name: Name,
    /// Its description, or an empty `String` for none.
    pub description: String,
}

/// Builds an [`AccountGroup`] with a freshly generated id and stores it,
/// returning that id.
pub struct Service<GR> {
    groups: GR,
}

impl<GR> Service<GR>
where
    GR: AccountGroupRepository,
{
    /// Takes the repository the service writes through.
    pub fn new(groups: GR) -> Self {
        Service { groups }
    }

    /// Stores the group and returns the id it was given.
    pub fn execute(&self, cmd: Command) -> Result<AccountGroupId, ServiceError> {
        let id = AccountGroupId::new();

        let group = AccountGroup::new(id, cmd.name, cmd.description);
        self.groups.create(&group)?;

        Ok(id)
    }
}

/// What can stop a group being created.
#[derive(Error, Debug)]
pub enum ServiceError {
    /// A repository operation failed (not found or storage error).
    #[error("{0}")]
    Repo(#[from] RepoError),
}
