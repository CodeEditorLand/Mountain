//! # LibraryMountain::IPC::WindServiceHandlers::URLHandler: URL handler channel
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
//!   - `urlHandler:open(uri)` → opens an `http`/`https`/`mailto`/`vscode` URI
//!     with the platform opener (`open`, `cmd /c start`, `xdg-open`), returning
//!     `true` when spawned; empty, non-string or `file://` URIs return `false`;
//!   - `urlHandler:handleURL(uri, options)` → ack `URLHandler:Handled`;
//!   - unknown `urlHandler:*` commands return `None`.
//! - `Create_URI(Options) -> Option<String>`: pure builder used by `Route` and
//!   the inline test.
//! - `MUST` refuse `file://` in `open` (mechanism: early
//!   `Ok(Value::Bool(false))`).
//!
//! ## Limits
//!
//! - `open` spawns the platform opener detached and does not wait for exit
//!   status, so a handler that fails after spawn still reports `true`.
//! - `create` does not percent-encode components; callers pass encoded values.
//! - `registerHandler` does not store or call the renderer handler.

use serde_json::{Value, json};

use crate::dev_log;

/// Builds a URI string from a URI string or `{ scheme, authority, path,
/// query, fragment }` options.
pub fn Create_URI(Options:&Value) -> Option<String> {

	match Options {
		Value::String(URI) if !URI.is_empty() => Some(URI.clone()),

		Value::Object(Object) => {
			let Scheme = Object.get("scheme").and_then(Value::as_str)?;

			if Scheme.is_empty() {
				return None;
			}

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let Query =
				Object.get("query").and_then(Value::as_str).unwrap_or("");

			let Fragment =
				Object.get("fragment").and_then(Value::as_str).unwrap_or("");

			let mut URI = format!(
				"{}://{}{}",

				Scheme,

				Object.get("authority").and_then(Value::as_str).unwrap_or(""),

				Path
			);

			if !Query.is_empty() {
				URI.push('?');

				URI.push_str(Query);
			}

			if !Fragment.is_empty() {
				URI.push('#');

				URI.push_str(Fragment);
			}

			Some(URI)
		},

		_ => None,
	}
}

/// Opens `URI` with the platform opener; refuses empty and `file://` URIs.
fn Open_URI(URI:&str) -> Result<bool, String> {

	let Scheme = URI.splitn(2, ':').next().unwrap_or("").to_lowercase();

	if URI.is_empty() || Scheme.is_empty() || Scheme == "file" {
		return Ok(false);
	}

	dev_log!("lifecycle", "urlHandler.open: {}", URI);

	super::PlatformOpener::Open_Detached(URI).map(|_| true)
}

/// Dispatches one `urlHandler:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"urlHandler:registerHandler" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UrlHandler:Registered",
			)))
		},

		"urlHandler:create" => {
			Some(match Arguments.first().and_then(Create_URI) {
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

			Some(Open_URI(URI).map(Value::Bool))
		},

		"urlHandler:handleURL" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"UrlHandler:Handled",
			)))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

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

		assert!(
			Route("urlHandler:registerHandler", &[])
				.expect("register arm")
				.is_ok()
		);

		assert!(Route("urlHandler:unknown", &[]).is_none());
	}
}
