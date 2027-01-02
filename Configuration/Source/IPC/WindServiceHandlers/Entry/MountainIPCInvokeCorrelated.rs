//! # LibraryMountain::IPC::WindServiceHandlers::Entry::MountainIPCInvokeCorrelated: correlated invoke entry
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle:tauri::AppHandle, command:String,
//!   Arguments:Vec<serde_json::Value>, CorrelationID:Option<String>) ->
//!   Result<serde_json::Value, String>`: forwards to
//!   `DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn` with `CorrelationID`.
//! - `MUST NOT` implement dispatch logic here; the wrapper makes one call to
//!   `DispatchMatch` (mechanism: body).
//! - With `ReactorObservation`, records the outcome through
//!   `IPC::ReactorObservation::Record::Invoke` after the forwarding call
//!   returns; the returned `Result` and its error are unchanged.
//!
//! ## Limits
//!
//! - Nothing at this level: the wrapper owns only the forwarding call.

/// Correlated entry point: forwards `command` and `CorrelationID` to
/// `DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn`.
///
/// `CorrelationID` is the `correlationID` that arrived as a sibling of
/// `method`/`params` on the wire; everything the request needs to be cancelled
/// keys off this id (see `IPC::Cancellation`).
///
/// # Errors
///
/// Propagates the error returned by
/// `DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn`.
pub async fn Fn(
	ApplicationHandle: tauri::AppHandle,

	command: String,

	Arguments: Vec<serde_json::Value>,

	CorrelationID: Option<String>,
) -> Result<serde_json::Value, String> {
	#[cfg(feature = "ReactorObservation")]
	let ObservedCommand = command.clone();

	let Outcome =
		crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn(
		ApplicationHandle,

		command,

		Arguments,

		CorrelationID,
	)
	.await;

	#[cfg(feature = "ReactorObservation")]
	crate::IPC::ReactorObservation::Record::Invoke(
		&ObservedCommand,
		Outcome.is_ok(),
		Outcome.as_ref().err().map(String::as_str),
	);

	Outcome
}
