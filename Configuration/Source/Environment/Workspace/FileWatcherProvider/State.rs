//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State: category router
//!
//! ## Contract
//!
//! - Declares the watcher state categories: `Deferred`, `Filters`, `Forwarding`
//!   and `Watchers`; each category keeps at most eight children.
//! - `MUST` keep each state leaf at its declared module path; the module tree
//!   is the state registry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its category.

pub mod Deferred;

pub mod Filters;

pub mod Forwarding;

pub mod Watchers;
