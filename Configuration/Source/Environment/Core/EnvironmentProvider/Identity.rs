//! # LibraryMountain::Environment::Core::EnvironmentProvider::Identity: identity leaves
//!
//! ## Contract
//!
//! - Declares the `Identity` leaves: `SessionIdentifier`, `NormalizeLanguage`, `ResolveLanguage`, `IsScheme`, `ResolveUriScheme`, `ResolveTerminalProfiles`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its own.

/// SessionIdentifier.
pub mod SessionIdentifier;

/// NormalizeLanguage.
pub mod NormalizeLanguage;

/// ResolveLanguage.
pub mod ResolveLanguage;

/// IsScheme.
pub mod IsScheme;

/// ResolveUriScheme.
pub mod ResolveUriScheme;

/// ResolveTerminalProfiles.
pub mod ResolveTerminalProfiles;
