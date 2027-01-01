//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup: provider registry lookup categories
//!
//! ## Categories
//!
//! - `Registration` groups the provider registration and unregistration leaves:
//!   `Register`, `RegisterWithExtension`, `ValidScheme`, `UnregisterByHandle`
//!   and `UnregisterByScheme`.
//! - `Queries` groups the registry query and clear leaves: `Clear`, `Lookup`,
//!   `SchemeOf`, `Snapshot` and `UnsupportedSchemeMessage`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Lookup::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Registration;

pub mod Queries;

pub use Registration::*;

pub use Queries::*;
