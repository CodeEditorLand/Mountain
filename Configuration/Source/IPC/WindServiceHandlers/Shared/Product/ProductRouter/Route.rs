//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Route::Fn: dispatches one `product:*` command, or `None` when unknown

/// Dispatches one `product:*` command, or `None` when unknown.
pub(crate) fn Fn(
	Command: &str,

	_Arguments: &[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"product:getProductConfiguration" => {
			Some(Ok(super::Product_Configuration::Fn()))
		},

		"product:getSystemVersion" => {
			Some(Ok(json!(super::System_Version::Fn())))
		},

		_ => None,
	}
}

use serde_json::{Map, Value, json};
