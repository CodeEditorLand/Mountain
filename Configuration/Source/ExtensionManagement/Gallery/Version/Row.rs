//! # LibraryMountain::ExtensionManagement::Gallery::Version::Row: version rows
//!
//! ## Contract
//!
//! - `Version_Row::Fn`: one row of the gallery `versions` array.
//! - `Sort_Versions::Fn`: sorts rows newest/platform-first and deduplicates.
//! - `Search_Versions::Fn`: versions array of a search entry.
//! - `Detail_Versions::Fn`: versions array of a detail entry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// One row of the gallery `versions` array.
pub mod Version_Row;

/// Sorts and deduplicates version rows.
pub mod Sort_Versions;

/// Versions array of a search entry.
pub mod Search_Versions;

/// Versions array of a detail entry.
pub mod Detail_Versions;
