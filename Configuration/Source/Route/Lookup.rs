//! # LibraryMountain::Route::Lookup: preset, profile and overlay lookup
//!
//! ## Contract
//!
//! - `Preset::Fn(Name)`: the named route preset.
//! - `Profile_Route::Fn(Profile)` and `Overlay_Route::Fn(Overlay)`: map every
//!   existing build profile and `.env.Land.*` overlay onto a preset (tier-only
//!   overlays return `None`); no configuration is discarded.
//! - Source Of Truth: the profile and overlay lookups derive their rows from
//!   the Water-generated `Generated::Index::Route::ROUTES` table when
//!   `Water_Generated` is on; the literal `Profiles` and `Overlays` tables
//!   remain the `--no-default-features` fallback.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each lookup.

pub mod Build;

pub mod Overlay_Route;

pub mod Preset;

pub mod Profile_Route;
