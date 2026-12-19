//! # Mountain::IPC::WindServiceHandlers::NativeHost::OpenExternal: opens a URI via opener or OS
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: accepts a URI string or
//!   `{uri|url}` object; forwards a scheme registered in `ExternalURIOpeners`
//!   to Cocoon as `url:openExternal`, otherwise hands the URI to the platform
//!   opener (`open` / `cmd /c start` / Linux `xdg-open`, `gnome-open`,
//!   `kde-open`, `x-www-browser`) and returns `true`.
//! - `MUST` answer `false` for a missing, empty or non-string argument, an
//!   empty scheme, a URI without `:` or the `file` scheme (mechanism: early
//!   `Ok(Value::Bool(false))` returns guarded by `match`).
//! - Refuses a platform opener failure when `Err` carries the command or stderr
//!   text (mechanism: `Result` and `M!(Guard(...))`).
//!
//! ## Limits
//!
//! - `AllowedSchemes` only classifies known schemes for the log; an unknown
//!   scheme is still forwarded to the OS opener.
//! - On Linux, a handler that spawns but exits non-zero does not record an
//!   error; only spawn failures fail the guard.
//! - A failed Cocoon notification is logged and still answers `true`.

use std::sync::Arc;

use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

/// Opens `uri` through a registered extension opener or the platform handler.
///
/// # Errors
///
/// Returns `Err` when the platform opener cannot be spawned or exits
/// unsuccessfully (Linux records only spawn errors).
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	// Accept both a plain URI string and the object shape
	// `{ uri: "..." }` that some VS Code callers emit.
	let url_str = match Arguments.first() {
		Some(Value::String(S)) => S.as_str(),

		Some(Value::Object(Obj)) => {
			M!(Alias_Text(Obj, "uri", "url", ""))
		},

		_ => return Ok(Value::Bool(false)),
	};

	if url_str.is_empty() {
		return Ok(Value::Bool(false));
	}

	dev_log!("lifecycle", "openExternal: {}", url_str);

	// Check whether an extension registered an opener for this scheme.
	// If so, forward the URI to Cocoon so the extension can handle it.
	let url_scheme = url_str.splitn(2, ':').next().unwrap_or("").to_lowercase();

	let registered_opener = RunTime
		.Environment
		.ApplicationState
		.Feature
		.ExternalURIOpeners
		.read(&url_scheme, |_, Opener| Opener.clone());

	match registered_opener {
		Some(Reg) => {
			dev_log!(
				"lifecycle",
				"openExternal: scheme '{}' handled by opener '{}' (ext {})",
				url_scheme,
				Reg.OpenerID,
				Reg.ExtensionID
			);

			let Payload = serde_json::json!({
				"openerId": Reg.OpenerID,
				"uri": url_str,
			});

			match crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_owned(),
				Store::Vocabulary::IPC::Url_Open_External.to_owned(),
				Payload,
			)
			.await
			{
				Err(E) => {
					dev_log!(
						"lifecycle",
						"warn: openExternal notify failed: {}",
						E
					);
				},

				Ok(_) => {},
			}

			return Ok(Value::Bool(true));
		},

		None => {},
	}

	// Block `file://` (arbitrary filesystem access) and URIs with no scheme.
	// `AllowedSchemes` only classifies known schemes for the log; an unknown
	// scheme is still forwarded to the OS default handler.
	let Scheme = url_str.splitn(2, ':').next().unwrap_or("").to_lowercase();

	let AllowedSchemes = [
		"http",
		"https",
		"mailto",
		"ftp",
		"vscode",
		"fcd",
		"ssh",
		"git",
		"x-github-client",
		"github-windows",
		"slack",
		"teams",
		"zoommtg",
		"tel",
		"callto",
	];

	if Scheme == "file" || Scheme.is_empty() || !url_str.contains(':') {
		dev_log!(
			"lifecycle",
			"warn: [OpenExternal] blocked scheme '{}' for uri '{}'",
			Scheme,
			url_str
		);

		return Ok(Value::Bool(false));
	}

	let IsKnownScheme = AllowedSchemes.contains(&Scheme.as_str());

	if !IsKnownScheme {
		dev_log!(
			"lifecycle",
			"[OpenExternal] unknown scheme '{}' - forwarding to OS anyway",
			Scheme
		);
	}

	#[cfg(target_os = "macos")]
	{
		use std::process::Command;

		let result =
			Command::new("open").arg(url_str).output().map_err(|Error| {
				format!("Failed to execute open command: {}", Error)
			})?;

		M!(Guard(
			result.status.success(),
			format!(
				"Failed to open URL: {}",
				String::from_utf8_lossy(&result.stderr)
			)
		));
	}

	#[cfg(target_os = "windows")]
	{
		use std::process::Command;

		let result = Command::new("cmd")
			.arg("/c")
			.arg("start")
			.arg(url_str)
			.output()
			.map_err(|Error| {
				format!("Failed to execute start command: {}", Error)
			})?;

		M!(Guard(
			result.status.success(),
			format!(
				"Failed to open URL: {}",
				String::from_utf8_lossy(&result.stderr)
			)
		));
	}

	#[cfg(target_os = "linux")]
	{
		use std::process::Command;

		let handlers = ["xdg-open", "gnome-open", "kde-open", "x-www-browser"];

		let mut last_error = String::new();

		for handler in handlers.iter() {
			let result = Command::new(handler).arg(url_str).output();

			match result {
				Ok(output) if output.status.success() => {
					dev_log!("lifecycle", "opened with {}", handler);

					break;
				},

				Err(e) => {
					last_error = e.to_string();

					continue;
				},

				_ => continue,
			}
		}

		M!(Guard(
			last_error.is_empty(),
			format!("Failed to open URL with any handler: {}", last_error)
		));
	}

	dev_log!("lifecycle", "opened URL: {}", url_str);

	Ok(Value::Bool(true))
}
