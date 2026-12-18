//! # Mountain::IPC::WindServiceHandlers::Extension: extension IPC atoms
//!
//! ## What this is
//!
//! Extension-management IPC handler atoms (one `pub async fn` per file, file
//! name mirrors function name): `ExtensionGetManifest`, `ExtensionInstall`,
//! `ExtensionUninstall`, `ExtensionZip`, plus helpers
//! `NotifyCocoonDeltaExtensions`, `UserExtensionDirectory` and
//! `VsixPathFromArgs`; the dispatcher routes
//! `extensions:install`/`extensions:uninstall`/`extensions:zip` here.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   installation.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ExtensionGetManifest;

pub mod ExtensionInstall;

pub mod ExtensionUninstall;

/// Archives an installed extension directory into a zip under the cache.
pub mod ExtensionZip;

pub mod NotifyCocoonDeltaExtensions;

pub mod UserExtensionDirectory;

pub mod VsixPathFromArgs;
