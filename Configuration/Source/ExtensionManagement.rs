//! # Mountain::ExtensionManagement: extension lifecycle
//!
//! ## What this is
//!
//! Extension lifecycle: `Scanner` scans bundled and user-installed extension
//! trees and parses `package.json` manifests, `VsixInstaller` installs VSIX
//! archives, `Gallery` is the Open VSX client behind the extension views;
//! Mountain owns discovery while activation runs in Cocoon over gRPC.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own scanning
//!   and installation.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Extension directory scanner: discovers bundled and user-installed
/// extensions.
pub mod Scanner;

/// The disabled-extension list and the extension-host delta it implies.
pub mod Enablement;

/// VSIX extension archive installation and extraction.
pub mod VsixInstaller;

/// Open VSX gallery client: search, query, download and control manifest.
pub mod Gallery;
