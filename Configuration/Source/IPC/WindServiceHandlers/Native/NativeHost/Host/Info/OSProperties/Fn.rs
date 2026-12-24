//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::OSProperties::Fn::Fn: returns host properties
//!

use serde_json::Value;

use super::{
	ComputeOSProperties::Fn::Fn as ComputeOSProperties,
	OSPropertiesCache::Const as OSPropertiesCache,
};

/// Returns the cached Electron-shaped OS properties, computing them on first
/// use.
///
/// Always returns `Ok`.
pub async fn Fn() -> Result<Value, String> {
	match OSPropertiesCache.get() {
		Some(Cached) => {
			return Ok(Cached.clone());
		},

		None => {},
	}

	let Result = ComputeOSProperties();

	let _ = OSPropertiesCache.set(Result.clone());

	Ok(Result)
}
