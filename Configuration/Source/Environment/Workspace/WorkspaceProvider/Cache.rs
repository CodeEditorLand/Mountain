//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Cache: find-files cache categories
//!
//! ## Categories
//!
//! - `State` groups the find-files cache state and entry leaves:
//!   `FindFilesCache`, `FindFilesCacheEntry`, `FindFilesCacheKey`,
//!   `FindFilesCacheTTL`, `FindFilesCacheCapacity` and `FindFilesInFlight`.
//! - `Operations` groups the find-files cache read/write operations:
//!   `ClearFindFilesCache`, `FindFilesCacheGet` and `FindFilesCachePut`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Cache::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod State;

pub mod Operations;

pub use State::*;

pub use Operations::*;
