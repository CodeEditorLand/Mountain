//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::EditSession: edit-session identity
//!
//! Router for the edit-session identity methods; each child owns one method.

#[path = "GetEditSessionIdentifier.rs"]
pub mod GetEditSessionIdentifier;

#[path = "MatchEditSessionIdentity.rs"]
pub mod MatchEditSessionIdentity;

#[path = "WillCreateEditSessionIdentity.rs"]
pub mod WillCreateEditSessionIdentity;

#[path = "UnregisterEditSessionIdentityProvider.rs"]
pub mod UnregisterEditSessionIdentityProvider;
