//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store: metadata storage
//!
//! ## Contract
//!
//! - `Path::Fn`: the metadata file path
//!   (`<FiddeeRoot>/extensions.metadata.json`); `Path::Schema` is the
//!   `"extension-metadata"` schema bound to the shared `Hosted::Persistence`
//!   store.
//! - `Open::Fn`: opens the shared store for the metadata record.
//! - `Load::Fn`: reads the metadata map through `Hosted::Persistence::Store`
//!   (versioned envelope, legacy bare-map migration on read, corruption backup,
//!   atomic write).
//! - `Profile_Key::Fn`: profile-scoped entry key.
//! - `Merge_Fields::Fn`: merge fields into one map entry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//! - Load-modify-save cycles are serialized by the shared store's per-path gate
//!   through `Store::Modify`; there is no module-local metadata lock.

/// The persisted metadata file path.
pub mod Path;

/// Opens the shared metadata store.
pub mod Open;

/// Reads the metadata map.
pub mod Load;

/// The profile-scoped key for one id and location.
pub mod Profile_Key;

/// Merges fields into one map entry.
pub mod Merge_Fields;
