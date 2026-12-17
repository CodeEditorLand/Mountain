//! # Mountain::Binary::Extension: extension startup utilities
//!
//! ## What this is
//!
//! Extension startup utilities called from `Binary::Main::AppLifecycle`:
//! configuring scan paths and populating the initial extension registry before
//! the workbench finishes loading; it declares `ScanPathConfigure` and
//! `ExtensionPopulate` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   scanning.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Resolve and register the extension scan-path list from config and defaults.
pub mod ScanPathConfigure;

/// Walk the scan paths, parse manifests, and populate the extension registry.
pub mod ExtensionPopulate;
