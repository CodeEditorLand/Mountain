//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::Policy: navigation policy and runtime snapshot
//!
//! Router for the protocol-scheme, navigation and snapshot operations; each
//! child owns one operation.

/// OfflineScript.
#[path = "OfflineScript.rs"]
pub mod OfflineScript;

/// IsValidProtocolScheme.
#[path = "IsValidProtocolScheme.rs"]
pub mod IsValidProtocolScheme;

/// IsNavigationAllowed.
#[path = "IsNavigationAllowed.rs"]
pub mod IsNavigationAllowed;

/// RuntimeSnapshot.
#[path = "RuntimeSnapshot.rs"]
pub mod RuntimeSnapshot;
