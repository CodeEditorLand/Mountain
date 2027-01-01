//! # LibraryMountain::IPC::WindServiceHandlers::Shared::URLHandler: URL handler channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   `urlHandler` channel methods the vanilla workbench uses:
//!   - `urlHandler:registerHandler` → ack `URLHandler:Registered` (the handler
//!     itself lives on the renderer side; Mountain records the registration);
//!   - `urlHandler:create(options)` → builds `<scheme>://<authority><path>`
//!     plus `?<query>` / `#<fragment>` from a URI string or an options object
//!     (`scheme`, `authority`, `path`, `query`, `fragment`), returning the
//!     string;
//!   - `urlHandler:open(uri)` → opens a URI whose scheme passes the shared
//!     `Common::URI::Scheme::Capability::OpenExternal` policy with the platform
//!     opener (`open`, `cmd /c start`, `xdg-open`), returning `true` when
//!     spawned; empty, non-string or disallowed URIs return `false`;
//!   - `urlHandler:handleURL(uri, options)` → ack `URLHandler:Handled`;
//!   - unknown `urlHandler:*` commands return `None`.
//! - `Create_URI(Options) -> Option<String>`: pure builder used by `Route` and
//!   the inline test.
//! - `MUST` refuse `file://` and every scheme outside the shared
//!   `Common::URI::Scheme::Capability::OpenExternal` policy (mechanism: early
//!   `Ok(Value::Bool(false))`).
//!
//! ## Limits
//!
//! - `open` spawns the platform opener detached and does not wait for exit
//!   status, so a handler that fails after spawn still reports `true`.
//! - `create` does not percent-encode components; callers pass encoded values.
//! - `registerHandler` does not store or call the renderer handler.

pub mod Create_URI;

pub mod Open_URI;

pub mod Route;

#[cfg(test)]
mod Test {
	#[test]
	fn Create_URI_Builds_From_Options() {
		assert_eq!(
			Create_URI(&json!({
				"scheme": "vscode",
				"authority": "file",
				"path": "/tmp/a.rs",
				"query": "windowId=1",
				"fragment": "L3",
			})),

			Some("vscode://file/tmp/a.rs?windowId=1#L3".to_string())
		);

		assert_eq!(
			Create_URI(&json!("https://example.com/")),

			Some("https://example.com/".to_string())
		);

		assert_eq!(Create_URI(&json!({ "path": "/tmp" })), None);

		assert_eq!(Create_URI(&json!(42)), None);

		// Empty and file:// URIs never spawn an opener.
		assert_eq!(
			Route("urlHandler:open", &[json!("")])
				.expect("open arm")
				.expect("open ok"),

			json!(false)
		);

		assert_eq!(
			Route("urlHandler:open", &[json!("file:///etc/passwd")])
				.expect("open arm")
				.expect("open ok"),

			json!(false)
		);

		assert_eq!(
			Route("urlHandler:open", &[json!("sky://event/x")])
				.expect("open arm")
				.expect("open ok"),

			json!(false)
		);

		assert_eq!(
			Route("urlHandler:open", &[json!("tauri://localhost")])
				.expect("open arm")
				.expect("open ok"),

			json!(false)
		);

		assert!(
			Route("urlHandler:registerHandler", &[])
				.expect("register arm")
				.is_ok()
		);

		assert!(Route("urlHandler:unknown", &[]).is_none());
	}

	use serde_json::json;

	use super::{
		Create_URI::Fn as Create_URI,
		Open_URI::Fn as Open_URI,
		Route::Fn as Route,
	};
}
