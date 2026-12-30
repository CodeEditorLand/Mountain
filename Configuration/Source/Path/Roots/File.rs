//! # LibraryMountain::Path::Roots::File: table file names
//!
//! ## Contract
//!
//! - `GeneratedModuleFile`, `GeneratedFeatureSurfaceFile`: the generated module
//!   index and feature-surface map file paths.
//! - `MUST` keep one spelling of the index file names.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each constant.

pub mod GeneratedFeatureSurfaceFile;

pub mod GeneratedModuleFile;
