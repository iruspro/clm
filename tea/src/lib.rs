//! **The Elm Architecture for the terminal**, over [`ratatui`].
//!
//! A program is a [`World`] — the route and context types it works in — and an
//! [`ElmModel`]: state, messages, and the `update`/`view`/`subscriptions`
//! triple. [`run`] joins them to a terminal and folds events into the model,
//! carrying out the [`Cmd`](crate::core::Cmd)s that come back: blocking work on
//! a worker thread, navigation against the window's history.

pub mod browser;
pub mod core;

mod runtime;

pub use core::{ElmModel, Error, Result, World};

pub use ratatui;
pub use runtime::run;
