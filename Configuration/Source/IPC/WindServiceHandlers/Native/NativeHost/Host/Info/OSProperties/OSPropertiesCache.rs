//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::OSProperties::OSPropertiesCache: cached host properties
//!

use std::sync::OnceLock;

use serde_json::Value;

/// Cached OS properties for the process lifetime.
pub(super) static Const:OnceLock<Value> = OnceLock::new();
