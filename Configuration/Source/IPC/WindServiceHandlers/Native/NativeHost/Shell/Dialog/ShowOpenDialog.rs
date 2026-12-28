//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Dialog::ShowOpenDialog: delegates to NativeDialog
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Arguments) -> Result<Value, String>`: delegates
//!   unchanged to
//!   `IPC::WindServiceHandlers::Native::NativeDialog::ShowOpenDialog::Fn` and
//!   returns its result.
//! - `MUST NOT` add local argument handling; `Arguments` are passed through
//!   untouched (mechanism: direct call).
//!
//! ## Limits
//!
//! - Owns no dialog logic; behaviour and errors are entirely the delegate's.

/// Delegates to `NativeDialog::ShowOpenDialog::Fn`.
///
/// # Errors
///
/// Propagates any `Err` from the delegate.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	crate::IPC::WindServiceHandlers::Native::NativeDialog::ShowOpenDialog::Fn(
		ApplicationHandle,

		Arguments,
	)
	.await
}

use serde_json::Value;

use tauri::AppHandle;
