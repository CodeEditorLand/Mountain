//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::Resource: provider registration and resource leaves
//!
//! Router for the registration guard and resource helper leaves; each child
//! owns one helper.

/// BridgeFailure.
#[path = "BridgeFailure.rs"]
pub mod BridgeFailure;

/// RequireRegistration.
#[path = "RequireRegistration.rs"]
pub mod RequireRegistration;

/// ResourceOfPath.
#[path = "ResourceOfPath.rs"]
pub mod ResourceOfPath;

/// ResourceOfURL.
#[path = "ResourceOfURL.rs"]
pub mod ResourceOfURL;
