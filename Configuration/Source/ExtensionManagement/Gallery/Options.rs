//! # LibraryMountain::ExtensionManagement::Gallery::Options: gallery options
//!
//! ## Contract
//!
//! - Declares `Query_Options` (`ProductVersion`, `ProductDate`,
//!   `IncludePreRelease`, `Compatible`, `Exclude`, `Source`,
//!   `VerifySignature`) and its default/from-object/from-args constructors.
//! - Declares `Search_Filters`: the `category:`/`tag:`/`featured` search-text
//!   parser shared by the router and the gallery search.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the type.

/// Version-selection options for gallery search, query and download.
pub mod Query_Options;

/// Parsed `category:`, `tag:` and `featured` search-text filters.
pub mod Search_Filters;
