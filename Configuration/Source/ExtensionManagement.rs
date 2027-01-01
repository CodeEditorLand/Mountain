//! # LibraryMountain::ExtensionManagement: extension lifecycle
//!
//! ## Contract
//!
//! - Schema index: declares `Scanner`, `Enablement`, `VSIXInstaller`,
//!   `Gallery`, `ProductDocument` (the one product-document reader),
//!   `ProductRecommendations` (product-configured recommendation ids) and
//!   `Profile` (per-profile extension membership manifest); holds no definition
//!   of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own discovery,
//!   enablement, installation and gallery access.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Extension directory scanner: discovers bundled and user-installed
/// extensions.
pub mod Scanner;

/// The disabled-extension list and the extension-host delta it implies.
pub mod Enablement;

/// VSIX extension archive installation and extraction.
pub mod VSIXInstaller;

/// Open VSX gallery client: search, query, download and control manifest.
pub mod Gallery;

/// The one reader of the application root's `product.json`.
pub mod ProductDocument;

/// Product-configured extension recommendation identifiers.
pub mod ProductRecommendations;

/// Headless extension management for the Mountain `Extension` CLI verb.
pub mod CLI;

/// Per-profile extension membership (`extensions.json` manifest).
pub mod Profile;
