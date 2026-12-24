//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::State::ScanGeneration: scan generation counter
//!

use std::sync::atomic::AtomicU64;

/// Monotonic generation counter for `ScannedExtensions` content.
///
/// Bumped by the extension scanner whenever the map changes after `ScanReady`
/// has fired (supplementary user-path merge, full-scan completion, rescans).
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled) static Static:AtomicU64 = AtomicU64::new(0);
