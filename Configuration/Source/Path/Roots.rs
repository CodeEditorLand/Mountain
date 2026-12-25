//! # LibraryMountain::Path::Roots: tree roots and table file names
//!
//! ## Contract
//!
//! - `Tree`: the Configuration roots and the `Mountain/` tile-id prefix.
//! - `File`: the generated/override index and table file paths.
//! - `MUST` keep one spelling of the tree roots and index file names.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each constant.

pub mod File;

pub mod Tree;
