//! # LibraryMountain::Route::Table: authored route tables
//!
//! ## Contract
//!
//! - `Presets`: the 23 authored named presets.
//! - `Profiles`: the 39 build profiles mapped onto presets.
//! - `Overlays`: the 13 `.env.Land.*` overlays and their implied routes.
//! - `Default_Route`: the build-time default preset (`LAND_BUILD_ROUTE`).
//! - `MUST` keep these literal tables for Maintain's source parser and the
//!   `--no-default-features` fallback; `Test/RouteGenerated.rs` pins them
//!   against the Water-generated rows.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each table.

pub mod Default_Route;

pub mod Overlays;

pub mod Presets;

pub mod Profiles;
