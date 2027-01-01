//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::CancelRequest: `github:cancelRequest`

/// Flags one pending GitHub request as cancelled.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	super::Service::CancelRequest(Arguments)
}

use serde_json::Value;
