//! # LibraryMountain::IPC::WindServiceHandlers::Shared::URLService::Local_Route::Fn: Local_Route

/// Sync subset of the `url` channel: `url:create` and `url:registerHandler`.
pub(crate) fn Fn(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"url:create" => {
			let Options = Arguments.first().cloned().unwrap_or(Value::Null);

			Some(match Create_URI(&Options) {
				Some(URI) => Ok(Value::String(URI)),

				None => {
					Err("url.create: expected a URI string or { scheme, \
						 authority, path, query, fragment }"
						.to_string())
				},
			})
		},

		"url:registerHandler" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"URL:HandlerRegistered",
				),
			))
		},

		_ => None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use super::super::URLHandler::Create_URI::Fn as Create_URI;

use crate::{
	IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
