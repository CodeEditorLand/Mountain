//! # LibraryMountain::ExtensionManagement::Enablement::Query: disabled-set reads
//!
//! ## Contract
//!
//! - `Disabled::Fn`: current effective disabled identifiers.
//! - `IsDisabled::Fn`: case-insensitive membership in `Disabled`.
//! - `Parse::Fn`: parses wire/storage shapes into normalised ids.
//! - `Collect::Fn`: reads ids from a JSON string, array of `{id}` or strings.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// The identifiers currently disabled.
pub mod Disabled;

/// Whether one identifier is disabled.
pub mod IsDisabled;

/// Parses a wire value into normalised ids.
pub mod Parse;

/// Reads ids from a wire value into an output vector.
pub mod Collect;
