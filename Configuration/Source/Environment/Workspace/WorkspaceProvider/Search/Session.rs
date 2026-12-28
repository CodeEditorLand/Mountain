//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Session: search sessions
//!
//! ## Categories
//!
//! - `Invocations` groups the search invocation values and operations:
//!   `SearchInvocation`, `SearchInvocations`, `OpenSearchInvocation`,
//!   `CloseSearchInvocation`, `SettleSearchInvocation`, `RecordSearchBatch` and
//!   `NextSearchSession`.
//! - `Guards` groups the timeout, session guard and drop helpers:
//!   `SearchInvocationTimeoutMilliseconds`, `SearchSessionGuard` and
//!   `ImplDrop`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Session::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Invocations;

pub mod Guards;

pub use Invocations::*;

pub use Guards::*;
