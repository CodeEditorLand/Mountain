//! # Mountain::IPC::WindServiceHandlers::NativeHost::ShowOpenDialog
//!
//! ## What this is
//!
//! Wire method `nativeHost:showOpenDialog`: delegates to
//! `NativeDialog::ShowOpenDialog::ShowOpenDialog`, preserving the stable
//! handler name while the file/folder picker lives under the NativeDialog
//! domain (replacing the old `canceled:true` stub that broke "Install from
//! VSIX...").
//!
//! ## What it refuses
//!
//! - Nothing locally: errors from the dialog handler propagate.

use serde_json::Value;
use tauri::AppHandle;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	crate::IPC::WindServiceHandlers::NativeDialog::ShowOpenDialog::Fn(
		ApplicationHandle,
		Arguments,
	)
	.await
}
