//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Session::Invocations: search invocation values and operations
//!
//! Router for the search invocation values and operations; each child owns one
//! item or operation.

#[path = "SearchInvocation.rs"]
pub mod SearchInvocation;

#[path = "SearchInvocations.rs"]
pub mod SearchInvocations;

#[path = "OpenSearchInvocation.rs"]
pub mod OpenSearchInvocation;

#[path = "CloseSearchInvocation.rs"]
pub mod CloseSearchInvocation;

#[path = "SettleSearchInvocation.rs"]
pub mod SettleSearchInvocation;

#[path = "RecordSearchBatch.rs"]
pub mod RecordSearchBatch;

#[path = "NextSearchSession.rs"]
pub mod NextSearchSession;
