//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Policy: scan predicates
//!
//! ## Contract
//!
//! - `IncludeTestExtensions::Fn`: whether the `Test` switch enables test-only
//!   extensions.
//! - `IsDeniedDirectory::Fn`: whether a top-level directory name is in the deny
//!   list.
//! - `IsTestOnlyExtension::Fn`: whether a directory name is a test-only
//!   extension.
//! - `HasCustomExtensionScanPath::Fn`: whether launch overrides or environment
//!   keys customise the extension scan roots (so the build-time manifest cache
//!   must not be treated as authoritative).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each predicate.

/// Whether test-only extensions are enabled.
pub mod IncludeTestExtensions;

/// Whether a top-level directory name is in the deny list.
pub mod IsDeniedDirectory;

/// Whether an extension directory name is test-only.
pub mod IsTestOnlyExtension;

/// Whether the launch customises the extension scan roots.
pub mod HasCustomExtensionScanPath;
