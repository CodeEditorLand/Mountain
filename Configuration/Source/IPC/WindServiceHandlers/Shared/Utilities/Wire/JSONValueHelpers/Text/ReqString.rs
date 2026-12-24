//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Text::ReqString: coercer
//!

use serde_json::Value;

/// Returns an owned copy of the string at `n`, or `msg` as `Err(String)`.
pub fn Fn(args:&[Value], n:usize, msg:&str) -> Result<String, String> {
	super::ReqStr::Fn(args, n, msg).map(str::to_string)
}
