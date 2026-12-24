//! # LibraryMountain::ExtensionManagement::Gallery::Version::Shape: extension shapes
//!
//! ## Contract
//!
//! - `Timestamp_Ms::Fn`: milliseconds since the Unix epoch for an ISO-8601
//!   timestamp.
//! - `Extension_Shape::Fn`: metadata every gallery extension row carries.
//! - `To_Extension::Fn`: maps one search entry to the gallery shape.
//! - `Detail_Extension::Fn`: maps one detail entry to the gallery shape.
//! - `Select_Download::Fn`: selects the platform download URL.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Milliseconds since the Unix epoch for a timestamp.
pub mod Timestamp_Ms;

/// Metadata every gallery extension row carries.
pub mod Extension_Shape;

/// Maps one search entry to the gallery shape.
pub mod To_Extension;

/// Maps one detail entry to the gallery shape.
pub mod Detail_Extension;

/// Selects the platform download URL.
pub mod Select_Download;
