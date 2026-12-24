//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Helpers: file-system helper categories
//!
//! ## Categories
//!
//! - `Scheme` groups the URI scheme and path leaves: `CrossSchemeRefusal`,
//!   `ResolveSchemePair`, `LocalPathOfUrl`, `SchemeOfPath` and `UrlScheme`.
//! - `Resource` groups the registration guard and resource leaves:
//!   `BridgeFailure`, `RequireRegistration`, `ResourceOfPath` and
//!   `ResourceOfUrl`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Helpers::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Scheme;

pub mod Resource;

pub use Scheme::*;

pub use Resource::*;
