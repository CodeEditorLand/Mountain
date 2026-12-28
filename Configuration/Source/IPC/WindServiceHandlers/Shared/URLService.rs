//! # LibraryMountain::IPC::WindServiceHandlers::Shared::URLService: `url` service channel
//!
//! ## Contract
//!
//! - `Route(RunTime, Command, Arguments) -> Option<Result<Value, String>>`:
//!   - `url:open(resource, options)`: builds the URI from a string or a `{
//!     scheme, authority, path, query, fragment }` object and opens it via
//!     `NativeHost::Shell::Open::OpenExternal` (registered extension openers
//!     first, then the platform opener); an empty or unparseable resource
//!     returns `false`;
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
//! - `url:open` delegates to `OpenExternal::Dispatch::Fn::Fn`, which blocks on the platform
//!   opener (macOS `open`, Windows `cmd /c start`, Linux handlers) and refuses
//!   `file://` and empty-scheme URIs.
//! - `url:create` does not percent-encode components; callers pass encoded
//!   values.

pub mod Local_Route;

pub mod Route;

#[cfg(test)]
mod Test {
	#[test]
	fn Local_Route_Creates_And_Registers() {
		assert_eq!(
			Local_Route(
				"url:create",

				&[
					json!({ "authority": "file", "path": "/tmp/a.rs", "scheme": "vscode" }),
				],
			)
			.expect("create arm")
			.expect("create ok"),

			json!("vscode://file/tmp/a.rs")
		);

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

	use serde_json::json;

	use super::{Local_Route::Fn as Local_Route, Route::Fn as Route};
}
