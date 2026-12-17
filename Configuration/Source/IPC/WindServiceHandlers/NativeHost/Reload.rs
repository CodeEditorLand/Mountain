//! # Mountain::IPC::WindServiceHandlers::NativeHost::Reload
//!
//! ## What this is
//!
//! Wire method `nativeHost:reload`: snapshots webview panels via Cocoon
//! `ExtHostWebviewPanels$serializeAllWebviewPanels` (1.5 s request, 1.7 s outer
//! timeout) into `__webview_panel_state__`, then reloads the main webview with
//! `location.reload()`; `PANEL_STATE_KEY` lives here because `Fn` alone reads
//! it.
//!
//! ## What it refuses
//!
//! - Serialize failures/timeouts are swallowed so reload stays instant; eval
//!   failure: `"reload eval failed: …"`.

use std::{sync::Arc, time::Duration};

use CommonLibrary::{Storage, Storage::Provider::Trait as _};
use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

const PANEL_STATE_KEY:&str = "__webview_panel_state__";

pub async fn Fn(
	ApplicationHandle:AppHandle,

	_Arguments:Vec<Value>,
) -> Result<Value, String> {
	dev_log!("lifecycle", "nativeHost:reload - reloading webview");

	// Best-effort webview panel snapshot before the renderer reload wipes
	// in-memory state. 1.5s budget: a slow serializer can hold up the
	// reload, but only briefly - past the budget we proceed without state.
	if crate::Vine::Client::IsClientConnected::Fn("cocoon-main") {
		let SerializeMethod =
			"ExtHostWebviewPanels$serializeAllWebviewPanels".to_string();

		let SerializeCall = crate::Vine::Client::SendRequest::Fn(
			"cocoon-main",
			SerializeMethod,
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
								PANEL_STATE_KEY.to_string(),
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

	Ok(Value::Null)
}
