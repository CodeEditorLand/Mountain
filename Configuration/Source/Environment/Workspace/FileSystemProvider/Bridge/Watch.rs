//! # Watch: watch leaves
//!
//! ## Contract
//!
//! - Declares the `Watch` leaves: `Watch`, `Unwatch`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Watch.
pub mod Watch;

/// Unwatch.
pub mod Unwatch;
