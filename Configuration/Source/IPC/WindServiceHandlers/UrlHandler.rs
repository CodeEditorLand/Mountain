//! # Mountain::IPC::WindServiceHandlers::UrlHandler: URL handler channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   `urlHandler` channel methods the vanilla workbench uses:
//!   - `urlHandler:registerHandler` → ack `UrlHandler:Registered` (the handler
//!     itself lives on the renderer side; Mountain records the registration);
//!   - `urlHandler:create(options)` → builds `<scheme>://<authority><path>`
//!     plus `?<query>` / `#<fragment>` from a URI string or an options object
//!     (`scheme`, `authority`, `path`, `query`, `fragment`), returning the
//!     string;
//!   - `urlHandler:open(uri)` → opens an `http`/`https`/`mailto`/`vscode` URI
//!     with the platform opener (`open`, `cmd /c start`, `xdg-open`), returning
//!     `true` when spawned; empty, non-string or `file://` URIs return `false`;
//!   - `urlHandler:handleURL(uri, options)` → ack `UrlHandler:Handled`;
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
		Value::String(Uri) if !Uri.is_empty() => Some(Uri.clone()),

		Value::Object(Object) => {
			let Scheme = Object.get("scheme").and_then(Value::as_str)?;

			if Scheme.is_empty() {
				return None;
			}

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let Query =
				Object.get("query").and_then(Value::as_str).unwrap_or("");

			let Fragment =
				Object.get("fragment").and_then(Value::as_str).unwrap_or("");

			let mut Uri = format!("{}://{}{}", Scheme, Authority, Path);

			if !Query.is_empty() {
				Uri.push('?');

				Uri.push_str(Query);
			}

			if !Fragment.is_empty() {
				Uri.push('#');

				Uri.push_str(Fragment);
			}

			Some(Uri)
		},

		_ => None,
	}
}

/// Opens `Uri` with the platform opener; refuses empty and `file://` URIs.
fn Open_URI(Uri:&str) -> Result<bool, String> {
	let Scheme = Uri.splitn(2, ':').next().unwrap_or("").to_lowercase();

	if Uri.is_empty() || Scheme.is_empty() || Scheme == "file" {
		return Ok(false);
	}

	dev_log!("lifecycle", "urlHandler.open: {}", Uri);

	let Spawn = if cfg!(target_os = "macos") {
		std::process::Command::new("open").arg(Uri).spawn()
	} else if cfg!(target_os = "windows") {
		std::process::Command::new("cmd").args(["/C", "start", "", Uri]).spawn()
	} else {
		std::process::Command::new("xdg-open").arg(Uri).spawn()
	};

	match Spawn {
		Ok(_) => Ok(true),

		Err(Error) => Err(format!("urlHandler.open: opener failed: {}", Error)),
	}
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
				Some(Uri) => Ok(Value::String(Uri)),

				None => Err(
					"urlHandler.create: expected a URI string or { scheme, \
				 authority, path, query, fragment }"
						.to_string(),
				),
			})
		},

		"urlHandler:open" => {
			let Some(Uri) = Arguments.first().and_then(Value::as_str) else {
				return Some(Ok(Value::Bool(false)));
			};

			Some(Open_URI(Uri).map(Value::Bool))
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
