//! # LibraryMountain::IPC::WindServiceHandlers::Entry::MountainIPCInvoke: uncorrelated invoke entry
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle:tauri::AppHandle, command:String,
//!   Arguments:Vec<serde_json::Value>) -> Result<serde_json::Value, String>`:
//!   forwards to `DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn` with no
//!   correlation id.
//! - `MUST NOT` implement dispatch logic here; the wrapper makes one call to
//!   `DispatchMatch` (mechanism: body).
//! - With `ReactorObservation`, records the outcome through
//!   `IPC::ReactorObservation::Record::Invoke` after the forwarding call
//!   returns; the returned `Result` and its error are unchanged.
//!
//! ## Limits
//!
//! - Nothing at this level: the wrapper owns only the forwarding call.

/// Forwards a command to the main IPC dispatcher in `DispatchMatch`.
///
/// # Errors
///
/// Propagates the error returned by
/// `DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn`.
pub async fn Fn(
	ApplicationHandle: tauri::AppHandle,

	command: String,

	Arguments: Vec<serde_json::Value>,
) -> Result<serde_json::Value, String> {
	#[cfg(feature = "ReactorObservation")]
	let ObservedCommand = command.clone();

	let Outcome =
		crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn(
		ApplicationHandle,

		command,

		Arguments,

		None,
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
