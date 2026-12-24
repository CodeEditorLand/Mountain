//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Target: target platform
//!
//! ## Contract
//!
//! - `Current_TargetPlatform::Fn`: host platform in VS Code's `TargetPlatform`
//!   spelling.
//! - `Is_Safe_Segment::Fn`: whether a registry segment is safe in a URL/cache
//!   name.
//! - `Preferred_Platform::Fn`: normalises a requested platform.
//! - `Platform_Rank::Fn`: orders platform rows (exact, universal, other).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Host platform in VS Code's `TargetPlatform` spelling.
pub mod Current_TargetPlatform;

/// Whether one registry path segment is safe.
pub mod Is_Safe_Segment;

/// Normalises a requested platform.
pub mod Preferred_Platform;

/// Orders a version's platform row.
pub mod Platform_Rank;
