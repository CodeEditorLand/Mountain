//! # LibraryMountain::Route::Branch::Feature: compile features a route needs
//!
//! ## Contract
//!
//! - `Required_Features::Fn(Route)`: the `Route*` Cargo feature names a build
//!   must enable to serve the route's branches.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the mapping.

pub mod Required_Features;
