//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine: engine ranges
//!
//! ## Contract
//!
//! - `Engine_Range_Allows::Fn`, `Engine_Range_Allows_At::Fn`: range check with
//!   optional product-date `notBefore` enforcement (delegates to
//!   `Hosted::ExtensionCompatibility`).
//! - `Is_Engine_Compatible::Fn`, `Is_Engine_Compatible_At::Fn`: manifest
//!   `engines` check.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each item.

/// Whether an engine range accepts a product version.
pub mod Engine_Range_Allows;

/// `Engine_Range_Allows` with a product date.
pub mod Engine_Range_Allows_At;

/// Whether a manifest's engines object accepts a product version.
pub mod Is_Engine_Compatible;

/// `Is_Engine_Compatible` with a product date.
pub mod Is_Engine_Compatible_At;
