//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions: extension query handlers
//!
//! ## Contract
//!
//! - `MUST` declare `ExtensionsGet`, `ExtensionsGetAll`,
//!   `ExtensionsGetInstalled`, `ExtensionsIsActive`, `ExtensionsRouter` and
//!   `GalleryManifest`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the queries and
//!   the router.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod ExtensionsGet;

pub mod ExtensionsGetAll;

pub mod ExtensionsGetInstalled;

pub mod ExtensionsIsActive;

pub mod ExtensionsRouter;

pub mod GalleryManifest;
