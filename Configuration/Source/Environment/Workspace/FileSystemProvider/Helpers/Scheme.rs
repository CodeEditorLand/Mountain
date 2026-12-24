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

/// LocalPathOfUrl.
#[path = "LocalPathOfUrl.rs"]
pub mod LocalPathOfUrl;

/// SchemeOfPath.
#[path = "SchemeOfPath.rs"]
pub mod SchemeOfPath;

/// UrlScheme.
#[path = "UrlScheme.rs"]
pub mod UrlScheme;
