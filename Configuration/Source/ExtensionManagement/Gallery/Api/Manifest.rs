//! # LibraryMountain::ExtensionManagement::Gallery::Api::Manifest: gallery manifest and clock
//!
//! ## Contract
//!
//! - `ControlManifest::Fn`: the empty control-manifest shape.
//! - `Now_Seconds::Fn`: seconds since the Unix epoch.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// The empty control-manifest shape.
pub mod ControlManifest;

/// Seconds since the Unix epoch.
pub mod Now_Seconds;
