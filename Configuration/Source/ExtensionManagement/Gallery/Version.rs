//! # LibraryMountain::ExtensionManagement::Gallery::Version: version shaping
//!
//! ## Contract
//!
//! - Declares `Candidate` (version candidates and filters), `Row` (version rows
//!   and ordering) and `Shape` (gallery extension shapes and download
//!   selection).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each shape.

/// Version candidates and filters.
pub mod Candidate;

/// Version rows and ordering.
pub mod Row;

/// Gallery extension shapes and download selection.
pub mod Shape;
