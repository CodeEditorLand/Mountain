//! # Mountain::Binary::IPC::InvokeCommand
//!
//! ## What this is
//!
//! Tauri command `MountainIPCInvoke`: accepts a method name, params and
//! optional `correlation_id` from Wind and delegates to
//! `WindServiceHandlers::mountain_ipc_invoke_correlated`; params arrays pass
//! through, other values wrap in a one-element array, and `correlationID` never
//! reaches the positional array.
//!
//! ## What it refuses
//!
//! - Invalid params array or handler failures: error strings.

use serde_json::Value;
use tauri::AppHandle;

/// Invoke IPC methods.
///
/// This command accepts method invocation requests from the Wind frontend
/// and delegates them to the WindServiceHandlers for execution.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
/// * `method` - Name of the method to invoke
/// * `params` - JSON object containing method parameters
///
/// # Returns
///
/// Returns the method execution result as JSON, or an error string.
///
/// # Errors
///
/// Returns an error if:
/// - Method does not exist
/// - Method execution fails
/// - Parameters are invalid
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
		serde_json::from_value(params)
			.map_err(|e| format!("Invalid params array: {}", e))?
	} else {
		vec![params]
	};

	// `correlationID` is a sibling of `method`/`params` on the wire, never an
	// element of `params` - it must not reach the handler's positional array.
	crate::IPC::WindServiceHandlers::mountain_ipc_invoke_correlated(
		app_handle,
		method,
		args,
		correlation_id,
	)
	.await
}
