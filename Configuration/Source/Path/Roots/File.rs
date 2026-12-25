//! # LibraryMountain::Path::Roots::File: table file names
//!
//! ## Contract
//!
//! - `GeneratedModuleFile`, `GeneratedMatrixFile`,
//!   `GeneratedFeatureSurfaceFile`, `OverrideModuleFile`, `OverrideMatrixFile`:
//!   the generated and override table file paths.
//! - `MUST` keep one spelling of the index file names.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each constant.

pub mod GeneratedFeatureSurfaceFile;

pub mod GeneratedMatrixFile;

pub mod GeneratedModuleFile;

pub mod OverrideMatrixFile;

pub mod OverrideModuleFile;
