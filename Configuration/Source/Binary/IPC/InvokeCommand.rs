//! # Mountain::Binary::IPC::InvokeCommand: correlated IPC invoke command
//!
//! ## Contract
//!
//! - `MountainIPCInvoke(app_handle, method, params, correlation_id) ->
//!   Result<Value, String>`: accepts a method name, params and an optional
//!   correlation id from Wind and delegates to
//!   `WindServiceHandlers::mountain_ipc_invoke_correlated`; array params pass
//!   through, other values wrap in a one-element array.
//! - `MUST NOT` place the correlation id inside the positional `params` array
//!   (mechanism: passed as a separate argument).
//! - Refuses an invalid params array or handler failure with error strings
//!   (mechanism: `Result`, `M!`).
//!
//! ## Limits
//!
//! - Does not validate the method name before delegating.

use serde_json::Value;
use tauri::AppHandle;

/// Invokes a method through the Wind service handlers and returns its JSON
/// result.
///
/// # Errors
///
/// Returns an error if `params` is not a valid array or the delegated handler
/// fails.
#[tauri::command(rename_all = "camelCase")]
pub async fn MountainIPCInvoke(
	app_handle:AppHandle,

	method:String,

	params:Value,

	correlation_id:Option<String>,
) -> Result<Value, String> {
	// Convert params to Vec<Value> - if params is an array use it, otherwise
	// wrap in array
	let args = if params.is_array() {
		M!(serde_json::from_value(params) |> Context("Invalid params array"))?
	} else {
		vec![params]
	};

	// The correlation id is a sibling of `method`/`params` on the wire, never
	// an element of `params` - it must not reach the handler's positional
	// array.
	crate::IPC::WindServiceHandlers::mountain_ipc_invoke_correlated(
		app_handle,
		method,
		args,
		correlation_id,
	)
	.await
}
