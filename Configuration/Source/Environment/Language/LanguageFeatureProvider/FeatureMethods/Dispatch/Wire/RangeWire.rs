//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::RangeWire: range and endpoint normalisation
//!
//! Router for range/endpoint wire normalisation; each child owns one leaf.

/// Range.
#[path = "Range.rs"]
pub mod Range;

/// Endpoint.
#[path = "Endpoint.rs"]
pub mod Endpoint;

/// FlatRange.
#[path = "FlatRange.rs"]
pub mod FlatRange;

/// ColorInfo.
#[path = "ColorInfo.rs"]
pub mod ColorInfo;

/// Context.
#[path = "Context.rs"]
pub mod Context;

/// Ranges.
#[path = "Ranges.rs"]
pub mod Ranges;

/// TextEdits.
#[path = "TextEdits.rs"]
pub mod TextEdits;
