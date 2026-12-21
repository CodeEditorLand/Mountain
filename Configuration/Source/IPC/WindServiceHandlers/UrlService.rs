//! # Mountain::IPC::WindServiceHandlers::UrlService: `url` service channel
//!
//! ## Contract
//!
//! - `Route(RunTime, Command, Arguments) -> Option<Result<Value, String>>`:
//!   - `url:open(resource, options)`: builds the URI from a string or a
//!     `{ scheme, authority, path, query, fragment }` object and opens it via
//!     `NativeHost::OpenExternal` (registered extension openers first, then the
//!     platform opener); an empty or unparseable resource returns `false`;
//!   - `url:create(options)`: returns the URI string from the same builder
//!     (`Err` when the scheme is missing);
//!   - `url:registerHandler`: acks `URL:HandlerRegistered` (the handler lives
//!     on the renderer's `urlHandler` channel);
//!   - any other `url:*` command returns `None`.
//! - `Local_Route(Command, Arguments)`: sync subset (`url:create`,
//!   `url:registerHandler`) used by `Route` and the inline test.
//! - `MUST NOT` handle `url:registerExternalUriOpener`: its constant arm in
//!   `DispatchMatch` owns the opener registry.
//!
//! ## Limits
//!
//! - `url:open` delegates to `OpenExternal::Fn`, which blocks on the platform
//!   opener (macOS `open`, Windows `cmd /c start`, Linux handlers) and refuses
//!   `file://` and empty-scheme URIs.
//! - `url:create` does not percent-encode components; callers pass encoded
//!   values.

use std::sync::Arc;

use serde_json::Value;

use super::UrlHandler::Create_URI;
use crate::{
	IPC::WindServiceHandlers::NativeHost::OpenExternal,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

/// Sync subset of the `url` channel: `url:create` and `url:registerHandler`.
pub(crate) fn Local_Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"url:create" => {
			let Options = Arguments.first().cloned().unwrap_or(Value::Null);

			Some(match Create_URI(&Options) {
				Some(Uri) => Ok(Value::String(Uri)),

				None => {
					Err(
						"url.create: expected a URI string or { scheme, \
						 authority, path, query, fragment }"
							.to_string(),
					)
				},
			})
		},

		"url:registerHandler" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"URL:HandlerRegistered",
			)))
		},

		_ => None,
	}
}

/// Dispatches one `url:*` command, or `None` when unknown.
pub async fn Route(
	RunTime:Arc<ApplicationRunTime>,

	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	if let Some(Handled) = Local_Route(Command, Arguments) {
		return Some(Handled);
	}

	match Command {
		"url:open" => {
			let Resource = Arguments.first().cloned().unwrap_or(Value::Null);

			let Some(Uri) = Create_URI(&Resource) else {
				return Some(Ok(Value::Bool(false)));
			};

			Some(OpenExternal::Fn(RunTime, vec![Value::String(Uri)]).await)
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;
	use serde_json::json;

	#[test]
	fn Local_Route_Creates_And_Registers() {
		let Created = Local_Route(
			"url:create",
			&[json!({ "scheme": "vscode", "authority": "file", "path": "/tmp/a.rs" })],
		)
		.expect("create arm")
		.expect("create ok");

		assert_eq!(Created, json!("vscode://file/tmp/a.rs"));

		assert!(
			Local_Route("url:create", &[json!({ "path": "/tmp" })])
				.expect("create arm")
				.is_err()
		);

		assert!(
			Local_Route("url:registerHandler", &[])
				.expect("register arm")
				.is_ok()
		);

		assert!(Local_Route("url:other", &[]).is_none());
	}
}
