//! # LibraryMountain::IPC::WindServiceHandlers::NativeHost::Reload: snapshots panels and reloads
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, _Arguments) -> Result<Value, String>`: when
//!   `cocoon-main` is connected, requests
//!   `ExtHostWebviewPanels$serializeAllWebviewPanels` (1500 ms request, 1700 ms
//!   outer timeout), stores a non-null result under `PanelStateKey`
//!   (`__webview_panel_state__`), then evaluates `location.reload()` in the
//!   `main` window and returns `null`.
//! - `MUST` treat the snapshot as best-effort: RPC errors, timeouts, a null
//!   snapshot and storage failures are logged and the reload still runs
//!   (mechanism: `match` arms with `dev_log!` and ignored results).
//! - Refuses a failed `eval` when `Err` carries `"reload eval failed: ..."`
//!   (mechanism: `Result` and `map_err`).
//!
//! ## Limits
//!
//! - Does not wait for the renderer to finish reloading.
//! - A missing `main` window skips the reload and still returns `null`.
//! - The stored snapshot is not restored by this module.
//!
//! Implementation detail: `PanelStateKey` is read only by `Fn`.

use std::{sync::Arc, time::Duration};

use Common::{Storage, Storage::Provider::Trait as _};

use serde_json::Value;

use tauri::{AppHandle, Manager};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

/// Storage key under which the webview panel snapshot is saved.
const PanelStateKey:&str = "__webview_panel_state__";

/// Snapshots webview panels, then reloads the `main` window.
///
/// # Errors
///
/// Returns `Err` when the `location.reload()` eval fails.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	_Arguments:Vec<Value>,
) -> Result<Value, String> {

	dev_log!("lifecycle", "nativeHost:reload - reloading webview");

	// Best-effort webview panel snapshot before the renderer reload wipes
	// in-memory state. 1.5s budget: a slow serializer can hold up the
	// reload, but only briefly - past the budget we proceed without state.
	if crate::Vine::Client::IsClientConnected::Fn("cocoon-main") {
		let SerializeCall = crate::Vine::Client::SendRequest::Fn(
			"cocoon-main",

			"ExtHostWebviewPanels$serializeAllWebviewPanels".to_string(),

			Value::Array(Vec::new()),

			1500,
		);

		match tokio::time::timeout(Duration::from_millis(1700), SerializeCall)
			.await
		{
			Ok(Ok(Snapshot)) if !Snapshot.is_null() => {
				match ApplicationHandle.try_state::<Arc<ApplicationRunTime>>() {
					Some(Runtime) => {
						match Runtime
							.inner()
							.Environment
							.UpdateStorageValue(
								true,

								PanelStateKey.to_string(),

								Some(Snapshot),
							)
							.await
						{
							Err(StoreError) => {
								dev_log!(
									"lifecycle",

									"warn: [Reload] Failed to persist webview \
									 panel snapshot: {:?}",
									StoreError
								);
							},

							Ok(_) => {},
						}
					},

					None => {},
				}
			},

			Ok(Ok(_)) => {
				// Empty / null snapshot - no panels needed serialization.
			},

			Ok(Err(gRPCError)) => {
				dev_log!(
					"lifecycle",

					"warn: [Reload] serializeAllWebviewPanels failed: {:?}",

					gRPCError
				);
			},

			Err(_) => {
				dev_log!(
					"lifecycle",

					"warn: [Reload] serializeAllWebviewPanels timed out - \
					 proceeding without panel state"
				);
			},
		}
	}

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			Window
				.eval("location.reload()")
				.map_err(|E| format!("reload eval failed: {E}"))?;
		},

		None => {},
	}

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:Reload"))
}
