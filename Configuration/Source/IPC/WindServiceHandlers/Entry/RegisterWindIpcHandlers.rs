//! # LibraryMountain::IPC::WindServiceHandlers::Entry::RegisterWindIpcHandlers: handler registration entry
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle:&tauri::AppHandle) -> Result<(), String>`: forwards
//!   handler registration to
//!   `DispatchMatch::Invoke::RegisterWindIpcHandlers::Fn`.
//! - `MUST NOT` implement registration logic here; the wrapper makes one call
//!   to `DispatchMatch` (mechanism: body).
//!
//! ## Limits
//!
//! - Nothing at this level: the wrapper owns only the forwarding call.

/// Forwards handler registration to `DispatchMatch`.
///
/// # Errors
///
/// Propagates the error returned by
/// `DispatchMatch::Invoke::RegisterWindIpcHandlers::Fn`.
pub fn Fn(ApplicationHandle:&tauri::AppHandle) -> Result<(), String> {
	crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::RegisterWindIpcHandlers::Fn(
		ApplicationHandle,
	)
}
