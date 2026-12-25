//! # LibraryMountain::ExtensionManagement::Gallery::API::Query: identifier queries
//!
//! ## Contract
//!
//! - `Query::Fn`: one registry entry per identifier.
//! - `Query_With::Fn`: identifier query with optional version/platform.
//! - `Query_With_Options::Fn`: identifier query with filters.
//! - `Query_Latest::Fn`: primary version per id.
//! - `Query_Latest_Options::Fn`: primary version per id with filters.
//! - `Query_Internal::Fn`: shared identifier query implementation.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// One registry entry per identifier.
pub mod Query;

/// Identifier query with optional version and platform.
pub mod Query_With;

/// Identifier query with filters.
pub mod Query_With_Options;

/// Primary version per id.
pub mod Query_Latest;

/// Primary version per id with filters.
pub mod Query_Latest_Options;

/// Shared identifier query implementation.
pub mod Query_Internal;
