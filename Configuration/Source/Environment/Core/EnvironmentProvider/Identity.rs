//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity: identity leaves
//!
//! ## Contract
//!
//! - Declares the `Identity` leaves: `SessionIdentifier`, `NormalizeLanguage`,
//!   `ResolveLanguage`, `IsScheme`, `ResolveURIScheme`,
//!   `ResolveTerminalProfiles`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// SessionIdentifier.
#[path = "Identity/SessionIdentifier.rs"]
pub mod SessionIdentifier;

/// NormalizeLanguage.
#[path = "Identity/NormalizeLanguage.rs"]
pub mod NormalizeLanguage;

/// ResolveLanguage.
#[path = "Identity/ResolveLanguage.rs"]
pub mod ResolveLanguage;

/// IsScheme.
#[path = "Identity/IsScheme.rs"]
pub mod IsScheme;

/// ResolveURIScheme.
#[path = "Identity/ResolveURIScheme.rs"]
pub mod ResolveURIScheme;

/// ResolveTerminalProfiles.
#[path = "Identity/ResolveTerminalProfiles.rs"]
pub mod ResolveTerminalProfiles;
