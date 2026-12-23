//! # LibraryMountain::Environment::WebviewProvider::Configuration: webview options and HTML
//!
//! ## Contract
//!
//! - `SetWebviewOptionsImpl(<Environment>, <Handle>, <Options>) -> Result<(),
//!   Error_Common::Enum>`: applies the `title` option to the webview window and
//!   `ActiveWebviews` state, emits `WebviewOptionsChanged` with `{Handle,
//!   Options}` and records a `webview.setOptions` span.
//! - `SetWebviewHTMLImpl(<Environment>, <Handle>, <HTML>) -> Result<(),
//!   Error_Common::Enum>`: stores `HTML` via `Webviews.SetHTML`, emits
//!   `WebviewSetHTML` with `{handle, html}` on the window, refreshes the
//!   process-wide `(extension, view type)` content cache and records a
//!   `webview.setHtml` span. When the HTML has no
//!   `Content-Security-Policy` meta tag it also sends the best-effort
//!   `ExtHostWebviews$onMissingCsp(handle, extensionId)` notification
//!   (matching `mainThreadWebviews.ts`'s `webview.onMissingCsp` wiring).
//! - `MUST` emit `WebviewOptionsChanged` even when the window is missing.
//! - Refuses unparseable options with `Error_Common::Enum::SerializationError`
//!   (mechanism: `serde_json::from_value` `Result`), a title set failure with
//!   `UserInterfaceInteraction`, a missing window for HTML with
//!   `WebviewNotFound`, and an emit failure with `IPCError` (mechanism:
//!   `map_err`).
//!
//! ## Limits
//!
//! - Applies only the `title` option; icon and other options are passed to the
//!   event but not stored or applied.
//! - `SetWebviewHTMLImpl` stores the HTML before checking the window, so a
//!   missing window still updates the stored HTML before returning
//!   `WebviewNotFound`.
//! - The CSP check is a case-insensitive substring scan for
//!   `content-security-policy` in the HTML, not an HTML parser: a comment or
//!   attribute mentioning the token suppresses the warning, and a webview
//!   whose CSP is injected only by the renderer is still reported as missing.
//!   The notification is best-effort (a failed send is ignored) and is sent
//!   for every `SetWebviewHTMLImpl` call whose HTML lacks the token, not only
//!   the first.

use std::collections::HashMap;
use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
};
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Configuration operations implementation for MountainEnvironment. Emits the
/// `webview.setOptions` OTLP span.
pub(super) async fn SetWebviewOptionsImpl(
	env:&MountainEnvironment,

	handle:String,

	options_value:Value,
) -> Result<(), Error_Common::Enum> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome =
		SetWebviewOptionsInner(env, handle.clone(), options_value).await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.setOptions",
		Start,
		&[("handle", handle.as_str()), ("outcome", Kind)]
	);

	Outcome
}

/// Applies the parsed `title` option and emits `WebviewOptionsChanged`.
async fn SetWebviewOptionsInner(
	env:&MountainEnvironment,

	handle:String,

	options_value:Value,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"extensions",
		"[WebviewProvider] Setting options for Webview: {}",
		handle
	);

	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(webview_window) => {
			let options_map:HashMap<String, Value> = serde_json::from_value(
				options_value.clone(),
			)
			.map_err(|error| {
				Error_Common::Enum::SerializationError {
					Description:format!(
						"Failed to parse Webview options: {}",
						error
					),
				}
			})?;

			// Update title
			match M!(options_map |> Key("title") |> Texted) {
				Some(title) => {
					webview_window.set_title(title).map_err(|error| {
						Error_Common::Enum::UserInterfaceInteraction {
							Reason:format!(
								"Failed to set Webview title: {}",
								error
							),
						}
					})?;

					// Update state
					env.ApplicationState
						.Feature
						.Webviews
						.ActiveWebviews
						.update(&handle, |_, state| {
							state.Title = title.to_string();
						});
				},

				None => {},
			}

			// Other options (e.g. icon) are passed to the event but not
			// applied or stored.
		},

		None => {},
	}

	// Emit options changed event
	env.ApplicationHandle
		.emit::<Value>(
			SkyEvent::Enum::WebviewOptionsChanged.AsStr(),
			json!({ "Handle": handle, "Options": options_value }),
		)
		.map_err(|error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to emit Webview options changed event: {}",
					error
				),
			}
		})?;

	Ok(())
}

/// Sets the HTML content of a Webview. Emits the `webview.setHtml` OTLP span.
pub(super) async fn SetWebviewHTMLImpl(
	env:&MountainEnvironment,

	handle:String,

	html:String,
) -> Result<(), Error_Common::Enum> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome = SetWebviewHTMLInner(env, handle.clone(), html).await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.setHtml",
		Start,
		&[("handle", handle.as_str()), ("outcome", Kind)]
	);

	Outcome
}

/// Stores the HTML and emits it on the target webview window.
async fn SetWebviewHTMLInner(
	env:&MountainEnvironment,

	handle:String,

	html:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"extensions",
		"[WebviewProvider] Setting HTML for Webview: {} ({} bytes)",
		handle,
		html.len()
	);

	// Capture the HTML on the webview state so reveal can re-serve it.
	env.ApplicationState.Feature.Webviews.SetHTML(&handle, html.clone());

	let HtmlBytes = html.len() as u64;

	let Now = super::Runtime::NowMilliseconds();

	let _ = env
		.ApplicationState
		.Feature
		.Webviews
		.UpdateRuntime(&handle, |State| {
			State.Performance.HtmlBytes = HtmlBytes;

			State.Performance.LastActivityAtMs = Now;
		});

	// Refresh the cross-panel content cache keyed by (extension, view type)
	// so a reopened panel of the same kind paints its last content.
	if let Some(Webview) = env.ApplicationState.Feature.Webviews.Get(&handle) {
		super::Cache::Put(
			&Webview.ExtensionIdentifier,
			&Webview.ViewType,
			&html,
		);
	}

	if !HasContentSecurityPolicy(&html) {
		if let Some(Webview) = env.ApplicationState.Feature.Webviews.Get(&handle) {
			let IPCProvider:Arc<dyn IPC::Provider::Trait> = env.Require();

			let _ = IPCProvider
				.SendNotificationToSideCar(
					"cocoon-main".to_string(),

					"ExtHostWebviews$onMissingCsp".to_string(),

					json!([handle.clone(), Webview.ExtensionIdentifier]),
				)
				.await;
		}
	}

	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(webview_window) => {
			webview_window
				.emit::<Value>(
					SkyEvent::Enum::WebviewSetHTML.AsStr(),
					json!({ "handle": handle, "html": html }),
				)
				.map_err(|error| {
					Error_Common::Enum::IPCError {
						Description:format!(
							"Failed to set Webview HTML: {}",
							error
						),
					}
				})?;

			Ok(())
		},

		None => Err(Error_Common::Enum::WebviewNotFound { Handle:handle }),
	}
}

/// Returns whether `HTML` mentions a Content-Security-Policy token.
fn HasContentSecurityPolicy(HTML:&str) -> bool {
	HTML.to_ascii_lowercase().contains("content-security-policy")
}
