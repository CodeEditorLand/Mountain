//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Overlay: metadata overlay
//!
//! ## Contract
//!
//! - `Apply::Fn`: overlays persisted metadata onto a scanned description.
//! - `Apply_With::Fn`: the same overlay against an already loaded map.
//! - `Apply_With_Profile::Fn`: profile-scoped overlay falling back to the base
//!   entry.
//! - `Identifier_String::Fn`: canonical identifier string of one description.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each step.

/// Overlays persisted metadata onto a scanned description.
pub mod Apply;

/// Overlays persisted metadata from an already loaded map.
pub mod Apply_With;

/// Profile-scoped overlay with base fallback.
pub mod Apply_With_Profile;

/// Canonical identifier string of one description.
pub mod Identifier_String;
