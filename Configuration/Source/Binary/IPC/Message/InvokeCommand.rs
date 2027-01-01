//! # LibraryMountain::Binary::IPC::Message::InvokeCommand: correlated IPC invoke command
//!
//! ## Contract
//!
//! - `MountainIPCInvoke(app_handle, method, params, correlation_id) ->
//!   Result<Value, String>`: accepts a method name, params and an optional
//!   correlation id from Wind and delegates to the transport-neutral
//!   `Transport::RendererAdapter::DispatchRendererMethod::Fn` through a
//!   `TauriRendererTransport::TransportTauriRendererTransport` wrapping
//!   `app_handle`; array params pass through, other values wrap in a
//!   one-element array.
//! - `MUST NOT` place the correlation id inside the positional `params` array
//!   (mechanism: passed as a separate argument).
//! - Refuses an invalid params array or handler failure with error strings
//!   (mechanism: `Result`, `M!`).
//! - With `ReactorObservation`, records the outcome through
//!   `IPC::ReactorObservation::Record::Invoke` after the dispatch returns; the
//!   returned `Result` and its error are unchanged.
//!
//! ## Limits
//!
//! - Does not validate the method name before delegating.
//! - The Tauri command boundary still receives the `AppHandle`; only the
//!   dispatch seam below it is transport-neutral.

/// Invokes a method through the transport-neutral renderer dispatch path and
/// returns its JSON result.
///
/// # Errors
///
/// Returns an error if `params` is not a valid array or the delegated handler
/// fails.
#[tauri::command(rename_all = "camelCase")]
pub async fn MountainIPCInvoke(
	app_handle: AppHandle,

	method: String,

	params: Value,

	correlation_id: Option<String>,
) -> Result<Value, String> {
	// The correlation id is a sibling of `method`/`params` on the wire, never
	// an element of `params` - it must not reach the handler's positional
	// array.
	let Transport =
		TauriRendererTransport::TransportTauriRendererTransport::New(
			app_handle,
		);

	#[cfg(feature = "ReactorObservation")]
	let ObservedMethod = method.clone();

	let Outcome =
		DispatchRendererMethod::Fn(&Transport, method, params, correlation_id)
			.await;

	#[cfg(feature = "ReactorObservation")]
	crate::IPC::ReactorObservation::Record::Invoke(
		&ObservedMethod,
		Outcome.is_ok(),
		Outcome.as_ref().err().map(String::as_str),
	);

	Outcome
}

use serde_json::Value;
use tauri::AppHandle;

use crate::Transport::RendererAdapter::{
	Operations::DispatchRendererMethod,
	Transport::TauriRendererTransport,
};
