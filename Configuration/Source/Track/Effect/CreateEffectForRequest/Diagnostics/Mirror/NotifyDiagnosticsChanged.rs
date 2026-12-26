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

	let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),

		"$acceptDiagnosticsChanged".to_string(),

		json!({ "entries": Entries, "owner": Owner, "uris": URIs }),
	)
	.await;
}

use serde_json::{Value, json};
