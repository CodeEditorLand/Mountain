//! # CreateEffectForRequest::Diagnostics::Mirror::NotifyDiagnosticsChanged: Cocoon mirror notification sender
//!
//! ## Contract
//!
//! - `Fn(&str, Vec<String>, Vec<Value>)`: sends the legacy
//!   `$acceptDiagnosticsChanged` mirror notification to Cocoon; the result is
//!   best-effort and ignored.
//!
//! ## Limits
//!
//! - Does not await or report the notification result.

/// Sends the legacy `$acceptDiagnosticsChanged` mirror notification to Cocoon;
/// the result is best-effort and ignored.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Editor::Diagnostics) async fn Fn(
	Owner:&str,

	URIs:Vec<String>,

	Entries:Vec<Value>,
) {

	#[cfg(feature = "ReactorBestEffort")]
	{
		crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
			"cocoon-main",

			&("$acceptDiagnosticsChanged".to_string()),

			json!({ "entries": Entries, "owner": Owner, "uris": URIs }),
		);
	}

	#[cfg(not(feature = "ReactorBestEffort"))]
	{
		match crate::Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"$acceptDiagnosticsChanged".to_string(),

			json!({ "entries": Entries, "owner": Owner, "uris": URIs }),
		)
		.await
		{
			Ok(()) => {},

			Err(Error) => {
				crate::dev_log!(
					"ipc",

					"warn: [SkyEmit] Cocoon notification failed: {:?}",

					Error
				);
			},
		}
	}
}

use serde_json::{Value, json};
