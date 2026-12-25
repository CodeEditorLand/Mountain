//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers::Scheme: URI scheme and path leaves
//!
//! Router for the URI scheme and path helper leaves; each child owns one
//! helper.

/// CrossSchemeRefusal.
#[path = "CrossSchemeRefusal.rs"]
pub mod CrossSchemeRefusal;

/// ResolveSchemePair.
#[path = "ResolveSchemePair.rs"]
pub mod ResolveSchemePair;

/// LocalPathOfURL.
#[path = "LocalPathOfURL.rs"]
pub mod LocalPathOfURL;

/// SchemeOfPath.
#[path = "SchemeOfPath.rs"]
pub mod SchemeOfPath;

/// URLScheme.
#[path = "URLScheme.rs"]
pub mod URLScheme;
