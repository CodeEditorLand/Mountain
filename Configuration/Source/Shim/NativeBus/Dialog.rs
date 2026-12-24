//! # LibraryMountain::Shim::NativeBus::Dialog: dialog handler
//!
//! ## Contract
//!
//! - `Fn(app_handle, method, args) -> Result<Value, String>`: dispatches
//!   `dialog:*` to the native dialog handlers.
//!
//! ## Limits
//!
//! - Propagates the delegate's `Err` (dialog worker join failure).

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;

/// Dispatches `dialog:*` to the native dialog handlers.
///
/// `dialog:showOpenDialog` mirrors `DispatchMatch`'s
/// `UserInterface.ShowOpenDialog` arm: it unwraps the native
/// `{ canceled, filePaths }` reply to a bare `string[]`.
/// `dialog:showSaveDialog` mirrors `UserInterface.ShowSaveDialog` and returns
/// the chosen path or `null`. `dialog:showMessageBox` returns the native `{
/// response }` object. Other dialog submethods are acknowledged with `null`.
///
/// # Errors
///
/// Propagates the delegate's `Err` (dialog worker join failure).
pub(super) async fn Fn(
	app_handle:&AppHandle,

	method:&str,

	args:&[Value],
) -> Result<Value, String> {
	match method {
		"dialog:showOpenDialog" | "showOpenDialog" => {
			let Response =
				crate::IPC::WindServiceHandlers::Native::NativeDialog::ShowOpenDialog::Fn(
					app_handle.clone(),

					args.to_vec(),
				)
				.await?;

			let Paths = M!(Response
				|> Key("filePaths")
				|> Listed
				|> Map(|V| V.clone())
				|> Default);

			Ok(Value::Array(Paths))
		},

		"dialog:showSaveDialog" | "showSaveDialog" => {
			crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Dialog::ShowSaveDialogUI::Fn(
				app_handle.clone(),
				args.to_vec(),
			)
			.await
		},

		"dialog:showMessageBox" | "showMessageBox" => {
			crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Dialog::ShowMessageBox::Fn(
				app_handle.clone(),
				args.to_vec(),
			)
			.await
		},

		_ => {
			dev_log!("nativebus", "dialog: {} ack (unsupported)", method);

			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New("Shim:NativeBus"),
			)
		},
	}
}
