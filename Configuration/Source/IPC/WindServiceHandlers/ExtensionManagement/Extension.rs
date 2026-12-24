//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension: extension-management IPC atoms
//!
//! ## Contract
//!
//! - `MUST` declare `ExtensionGetManifest`, `ExtensionInstall`,
//!   `ExtensionUninstall`, `ExtensionZIP`, `NotifyCocoonDeltaExtensions`,
//!   `UserExtensionDirectory` and `VSIXPathFromArgs`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own manifest
//!   reading, installation and packaging.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `extensions:getManifest` - read a VSIX manifest without installing.
pub mod ExtensionGetManifest;

/// `extensions:install` - install a local VSIX into the user extension
/// directory.
pub mod ExtensionInstall;

/// `extensions:uninstall` - remove an installed extension and notify Cocoon.
pub mod ExtensionUninstall;

/// `extensions:zip` and VSIX packaging helpers.
pub mod ExtensionZIP;

/// Post-install/uninstall `$deltaExtensions` notification.
pub mod NotifyCocoonDeltaExtensions;

/// Resolves the user-scope extension install directory.
pub mod UserExtensionDirectory;

/// Extracts a VSIX path from the first install argument.
pub mod VSIXPathFromArgs;
