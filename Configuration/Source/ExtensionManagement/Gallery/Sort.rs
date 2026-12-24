//! # LibraryMountain::ExtensionManagement::Gallery::Sort: gallery sorting
//!
//! ## Contract
//!
//! - `Normalize_SortBy::Fn`: maps a sort field to the registry `sortBy`.
//! - `Normalize_SortOrder::Fn`: maps an order to `asc`/`desc`.
//! - `Client_Sort_Key::Fn`: client-side sort field for text sorts.
//! - `Sort_Value::Fn`: lowercased field value for client-side ordering.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Maps a sort field to the registry `sortBy`.
pub mod Normalize_SortBy;

/// Maps an order to `asc`/`desc`.
pub mod Normalize_SortOrder;

/// Client-side sort field for text sorts.
pub mod Client_Sort_Key;

/// Lowercased field value for client-side ordering.
pub mod Sort_Value;
