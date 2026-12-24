//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::State::InstalledCache: per-type cached responses
//!

/// Per-type cached `ILocalExtension[]` responses.
///
/// Building the `ILocalExtension[]` once per type and returning the cached
/// `Value` on subsequent calls avoids re-serializing ~1.8 MB on every
/// `getInstalled` call. Keyed by type filter: index 0 = none (all), 1 = System
/// (0), 2 = User (1).
///
/// Each slot stores the `ScanGeneration` it was built against and is valid only
/// while that generation is current. The scanner notifies `ScanReady` as soon
/// as the pre-baked (builtins-only) manifest cache lands and merges the
/// user-path scan results afterwards in the background; a builtins-only
/// response cached during that window must not survive the merge, so the
/// scanner bumps the generation and the next call rebuilds from the merged map.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled) static Static:[Mutex<Option<(u64, Value)>>; 3] =
	[Mutex::new(None), Mutex::new(None), Mutex::new(None)];

use parking_lot::Mutex;

use serde_json::Value;
