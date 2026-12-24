//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::PositionWire: position serialisation and DTO mapping
//!
//! Router for position wire serialisation, URL parsing and DTO mapping; each
//! child owns one leaf.

/// Position.
#[path = "Position.rs"]
pub mod Position;

/// Positions.
#[path = "Positions.rs"]
pub mod Positions;

/// UrlOf.
#[path = "UrlOf.rs"]
pub mod UrlOf;

/// Locations.
#[path = "Locations.rs"]
pub mod Locations;
