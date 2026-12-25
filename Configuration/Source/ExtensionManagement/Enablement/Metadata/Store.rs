//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store: metadata storage
//!
//! ## Contract
//!
//! - `Path::Fn`: the metadata file path
//!   (`<FiddeeRoot>/extensions.metadata.json`).
//! - `Lock::Const`, `Guard::Fn`: the in-process metadata file lock.
//! - `Load::Fn`, `Save::Fn`: read and atomically write the metadata map.
//! - `Profile_Key::Fn`: profile-scoped entry key.
//! - `Merge_Fields::Fn`: merge fields into one map entry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.

/// The persisted metadata file path.
pub mod Path;

/// The in-process metadata file lock.
pub mod Lock;

/// The in-process metadata file lock guard.
pub mod Guard;

/// Reads the metadata map.
pub mod Load;

/// Writes the metadata map atomically.
pub mod Save;

/// The profile-scoped key for one id and location.
pub mod Profile_Key;

/// Merges fields into one map entry.
pub mod Merge_Fields;
