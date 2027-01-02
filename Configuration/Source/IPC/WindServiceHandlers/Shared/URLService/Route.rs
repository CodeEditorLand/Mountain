//! # LibraryMountain::IPC::WindServiceHandlers::Shared::URLService::Route::Fn: dispatches one `url:*` command, or `None` when unknown

/// Dispatches one `url:*` command, or `None` when unknown.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Command: &str,

	Arguments: &[Value],
) -> Option<Result<Value, String>> {
	if let Some(Handled) = super::Local_Route::Fn(Command, Arguments) {
		return Some(Handled);
	}

	match Command {
		"url:open" => {
			let Resource = Arguments.first().cloned().unwrap_or(Value::Null);

			let Some(URI) = Create_URI(&Resource) else {
				return Some(Ok(Value::Bool(false)));
			};

			Some(
				OpenExternal::Dispatch::Fn::Fn(
					RunTime,
					vec![Value::String(URI)],
				)
				.await,
			)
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
