//! # LibraryMountain::Route::Table: authored route tables
//!
//! ## Contract
//!
//! - `Default_Route`: the build-time default preset (`LAND_BUILD_ROUTE`).
//! - The authored preset, profile and overlay tables live in
//!   `Common::Domain::Route`; callers import that owner directly.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each table.

pub mod Default_Route;
