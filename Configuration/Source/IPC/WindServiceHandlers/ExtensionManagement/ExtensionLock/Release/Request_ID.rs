//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Release::Request_ID: read the request id
//!

/// Reads `requestId` from either `[requestId]` or `[windowId, requestId]`.
pub(super) fn Fn(Arguments:&[Value]) -> Option<&str> {
	// A two-or-more-argument call is the proxy shape, even when its window id
	// is a string label such as `"main"`.
	if Arguments.len() >= 2 {
		return Arguments.get(1).and_then(Value::as_str);
	}

	Arguments.first().and_then(Value::as_str)
}

use serde_json::Value;
