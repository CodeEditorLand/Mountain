//! # LibraryMountain::ExtensionManagement::Enablement::Delta: extension-host delta
//!
//! ## Contract
//!
//! - `Applied::Const`: the disabled set last given to the extension host.
//! - `Remember::Fn`: records the current disabled set as the last-applied
//!   state.
//! - `Sync::Fn`: diffs the current set against the recorded set and sends
//!   `$deltaExtensions`.
//! - `Extension_Value::Fn`: serialised descriptor for one scanned extension.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each item.

/// The disabled set last given to the extension host.
pub mod Applied;

/// Records the current disabled set as last-applied.
pub mod Remember;

/// Diffs and sends `$deltaExtensions`.
pub mod Sync;

/// Serialised descriptor for one scanned extension.
pub mod Extension_Value;
