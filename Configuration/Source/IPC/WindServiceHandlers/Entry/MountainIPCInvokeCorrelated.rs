//! # LibraryMountain::IPC::WindServiceHandlers::Entry::MountainIPCInvokeCorrelated: correlated invoke entry
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle:tauri::AppHandle, command:String,
//!   Arguments:Vec<serde_json::Value>, CorrelationID:Option<String>) ->
//!   Result<serde_json::Value, String>`: forwards to
//!   `DispatchMatch::Invoke::MountainIPCInvoke::Fn` with `CorrelationID`.
//! - `MUST NOT` implement dispatch logic here; the wrapper makes one call to
//!   `DispatchMatch` (mechanism: body).
//!
//! ## Limits
//!
//! - Nothing at this level: the wrapper owns only the forwarding call.

/// Correlated entry point: forwards `command` and `CorrelationID` to
/// `DispatchMatch::Invoke::MountainIPCInvoke::Fn`.
///
/// `CorrelationID` is the `correlationID` that arrived as a sibling of
/// `method`/`params` on the wire; everything the request needs to be cancelled
/// keys off this id (see `IPC::Cancellation`).
///
/// # Errors
///
/// Propagates the error returned by
/// `DispatchMatch::Invoke::MountainIPCInvoke::Fn`.
pub async fn Fn(
	ApplicationHandle:tauri::AppHandle,

	command:String,

	Arguments:Vec<serde_json::Value>,

	CorrelationID:Option<String>,
) -> Result<serde_json::Value, String> {
	crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn(
		ApplicationHandle,

		command,

		Arguments,

		CorrelationID,
	)
	.await
}
