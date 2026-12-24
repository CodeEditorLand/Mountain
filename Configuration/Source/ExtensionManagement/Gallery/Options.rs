//! # LibraryMountain::ExtensionManagement::Gallery::Options: gallery options
//!
//! ## Contract
//!
//! - Declares `Query_Options` (`ProductVersion`, `ProductDate`,
//!   `IncludePreRelease`, `Compatible`) and its default/from-object/from-args
//!   constructors.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the type.

/// Version-selection options for gallery search, query and download.
pub mod Query_Options;
