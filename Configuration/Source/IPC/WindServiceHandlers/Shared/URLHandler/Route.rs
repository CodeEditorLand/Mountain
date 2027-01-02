//! # LibraryMountain::IPC::WindServiceHandlers::Shared::URLHandler::Route::Fn: dispatches one `urlHandler:*` command, or `None` when unknown

/// Dispatches one `urlHandler:*` command, or `None` when unknown.
pub fn Fn(Command: &str, Arguments: &[Value]) -> Option<Result<Value, String>> {
	match Command {
		"urlHandler:registerHandler" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"URLHandler:Registered",
				),
			))
		},

		"urlHandler:create" => {
			Some(match Arguments.first().and_then(super::Create_URI::Fn) {
				Some(URI) => Ok(Value::String(URI)),

				None => Err(
					"urlHandler.create: expected a URI string or { scheme, \
				 authority, path, query, fragment }"
						.to_string(),
				),
			})
		},

		"urlHandler:open" => {
			let Some(URI) = Arguments.first().and_then(Value::as_str) else {
				return Some(Ok(Value::Bool(false)));
			};

			Some(super::Open_URI::Fn(URI).map(Value::Bool))
		},

		"urlHandler:handleURL" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"URLHandler:Handled",
				),
			))
		},

		_ => None,
	}
}

use serde_json::{Value, json};

use crate::dev_log;
