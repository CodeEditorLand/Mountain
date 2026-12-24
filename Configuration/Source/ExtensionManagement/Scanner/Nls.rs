//! # LibraryMountain::ExtensionManagement::Scanner::Nls: NLS bundle resolution
//!
//! ## Contract
//!
//! - `ManifestContainsNLSPlaceholders::Fn`: whether a manifest value contains
//!   any `%placeholder%` string.
//! - `Preferred_Locales::Fn`: display locales to try for localized bundles.
//! - `Read_NLS_File::Fn`: parses one NLS JSON file into `{key -> message}`.
//! - `LoadNLSBundle::Fn`: loads the default and localized NLS bundles.
//! - `ResolveNLSPlaceholdersInner::Fn`: resolves placeholders in one manifest
//!   value and counts replacements/unresolved keys.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each step.

/// Whether a manifest value contains NLS placeholders.
pub mod ManifestContainsNLSPlaceholders;

/// Display locales to try for localized bundles.
pub mod Preferred_Locales;

/// Parses one NLS JSON file.
pub mod Read_NLS_File;

/// Loads an extension's NLS bundles.
pub mod LoadNLSBundle;

/// Resolves placeholders in a manifest value.
pub mod ResolveNLSPlaceholdersInner;
