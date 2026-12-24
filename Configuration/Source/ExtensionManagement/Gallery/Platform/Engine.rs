//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine: engine ranges
//!
//! ## Contract
//!
//! - `Version_Range::Struct`: one parsed `engines.vscode` range.
//! - `Parse_Range::Fn`, `Parse_NotBefore::Fn`, `Parse_ProductDate::Fn`: range
//!   and product-date parsers.
//! - `Engine_Range_Allows::Fn`, `Engine_Range_Allows_At::Fn`: range check with
//!   optional product-date `notBefore` enforcement.
//! - `Is_Engine_Compatible::Fn`, `Is_Engine_Compatible_At::Fn`: manifest
//!   `engines` check.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each item.

/// One parsed `engines.vscode` range.
pub mod Version_Range;

/// Parses one `engines.vscode` range.
pub mod Parse_Range;

/// Parses an engine pre-release date suffix.
pub mod Parse_NotBefore;

/// Parses a product date.
pub mod Parse_ProductDate;

/// Whether an engine range accepts a product version.
pub mod Engine_Range_Allows;

/// `Engine_Range_Allows` with a product date.
pub mod Engine_Range_Allows_At;

/// Whether a manifest's engines object accepts a product version.
pub mod Is_Engine_Compatible;

/// `Is_Engine_Compatible` with a product date.
pub mod Is_Engine_Compatible_At;
