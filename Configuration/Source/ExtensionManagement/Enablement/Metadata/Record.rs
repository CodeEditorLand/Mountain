//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Record: metadata entries
//!
//! ## Contract
//!
//! - `Get::Fn`: stored metadata object for one extension id.
//! - `All::Fn`: whole persisted metadata map.
//! - `Merge::Fn`: merges fields into the persisted object for an id.
//! - `Merge_Profile::Fn`: merges into base and profile-scoped entries.
//! - `Remove::Fn`: drops the base and every profile-scoped entry for an id.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each operation.

/// Stored metadata object for one extension id.
pub mod Get;

/// Whole persisted metadata map.
pub mod All;

/// Merges fields into one persisted entry.
pub mod Merge;

/// Merges fields into base and profile-scoped entries.
pub mod Merge_Profile;

/// Removes persisted metadata for one extension id.
pub mod Remove;
