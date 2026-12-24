//! # LibraryMountain::ExtensionManagement::Gallery::Api::Search: gallery search
//!
//! ## Contract
//!
//! - `Search::Fn`: free-text gallery search.
//! - `Search_With::Fn`: optioned search.
//! - `Search_With_Options::Fn`: search with pre-release and engine filters.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Free-text gallery search.
pub mod Search;

/// Optioned gallery search.
pub mod Search_With;

/// Gallery search with pre-release and engine filters.
pub mod Search_With_Options;
