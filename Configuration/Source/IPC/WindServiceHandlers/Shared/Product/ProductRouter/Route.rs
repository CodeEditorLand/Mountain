//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Route::Fn: Route
//!

use serde_json::{Map, Value, json};

/// Dispatches one `product:*` command, or `None` when unknown.
pub(crate) fn Fn(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"product:getProductConfiguration" => Some(Ok(super::Product_Configuration::Fn())),

		"product:getSystemVersion" => Some(Ok(json!(super::System_Version::Fn()))),

		_ => None,
	}
}
