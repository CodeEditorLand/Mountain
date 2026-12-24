//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Session::Guards: search session guards
//!
//! Router for the timeout, session guard and drop helpers; each child owns one
//! item or trait implementation.

#[path = "SearchInvocationTimeoutMilliseconds.rs"]
pub mod SearchInvocationTimeoutMilliseconds;

#[path = "SearchSessionGuard.rs"]
pub mod SearchSessionGuard;

#[path = "ImplDrop.rs"]
pub mod ImplDrop;
