//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::Reload::Fn::Fn: snapshots panels and reloads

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
	if Vine::Client::Connection::IsClientConnected::Fn("cocoon-main") {
		let SerializeCall = Vine::Client::Dispatch::SendRequest::Fn(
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
			M!((Window
				.eval("location.reload()")) |> Context("reload eval failed"))?;
		},

		None => {},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New("NativeHost:Reload"),
	)
}

use std::{sync::Arc, time::Duration};

use Common::{Storage, Storage::Provider::StorageProviderTrait as _};

use serde_json::Value;

use tauri::{AppHandle, Manager};

use super::PanelStateKey::Const as PanelStateKey;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
