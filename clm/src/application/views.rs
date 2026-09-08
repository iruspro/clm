//! Read models: one module per screen, each querying the database directly.
//!
//! Views bypass the domain on purpose. A screen wants rows already joined and
//! totalled, which is not what an aggregate is shaped for — so they return
//! plain data (raw discriminants, signed minor units) for the caller to read.

pub mod accounts;
pub mod groups;
pub mod journal;
pub mod summary;

use sea_query::Order as SeaOrder;

/// Which way a view sorts.
#[derive(Debug, Clone, Copy)]
pub enum Order {
    /// Smallest first.
    Asc,
    /// Largest first.
    Desc,
}

impl From<Order> for SeaOrder {
    fn from(value: Order) -> Self {
        match value {
            Order::Asc => SeaOrder::Asc,
            Order::Desc => SeaOrder::Desc,
        }
    }
}
