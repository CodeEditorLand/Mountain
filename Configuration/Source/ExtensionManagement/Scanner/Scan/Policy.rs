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
