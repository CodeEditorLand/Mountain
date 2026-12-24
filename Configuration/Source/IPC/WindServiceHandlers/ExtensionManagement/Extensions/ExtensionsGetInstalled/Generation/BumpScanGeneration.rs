//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::Generation::BumpScanGeneration: invalidate installed cache
//!

use std::sync::atomic::Ordering;

use super::super::State::ScanGeneration;

/// Invalidates every cached `extensions:getInstalled` response by advancing the
/// scan generation. Called by the extension scanner after it merges new
/// results into `ScannedExtensions`.
pub fn Fn() { ScanGeneration::Static.fetch_add(1, Ordering::SeqCst); }
