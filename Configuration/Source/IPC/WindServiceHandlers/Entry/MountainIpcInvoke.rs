//! # LibraryMountain::IPC::WindServiceHandlers::Entry::MountainIpcInvoke: uncorrelated invoke entry
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle:tauri::AppHandle, command:String,
//!   Arguments:Vec<serde_json::Value>) -> Result<serde_json::Value, String>`:
//!   forwards to `DispatchMatch::Invoke::MountainIpcInvoke::Fn` with no
//!   correlation id.
//! - `MUST NOT` implement dispatch logic here; the wrapper makes one call to
//!   `DispatchMatch` (mechanism: body).
//!
//! ## Limits
//!
//! - Nothing at this level: the wrapper owns only the forwarding call.

/// Forwards a command to the main IPC dispatcher in `DispatchMatch`.
///
/// # Errors
///
/// Propagates the error returned by
/// `DispatchMatch::Invoke::MountainIpcInvoke::Fn`.
pub async fn Fn(
	ApplicationHandle:tauri::AppHandle,

	command:String,

	Arguments:Vec<serde_json::Value>,
) -> Result<serde_json::Value, String> {
	crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIpcInvoke::Fn(
		ApplicationHandle,

		command,

		Arguments,

		None,
	)
	.await
}
