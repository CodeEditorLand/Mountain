//! # Mountain::ProcessManagement::CocoonManagement::RestoreWebviewPanels
//!
//! ## What this is
//!
//! Restores webview panels persisted before the previous reload: reads the
//! `__webview_panel_state__` array from global storage, asks Cocoon
//! `ExtHostWebviewPanels$deserializeWebviewPanel` for each entry (5 s timeout,
//! per-panel failures logged) and clears the cache afterwards.
//!
//! ## What it refuses
//!
//! - Nothing locally: entries without a `viewType` are skipped; read/clear
//!   failures are ignored.

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

pub(crate) async fn Fn(SideCarID:&str, Environment:&Arc<MountainEnvironment>) {
	// Webview panel restore: any panels persisted before the previous
	// reload landed in global storage under `__webview_panel_state__`.
	// Now that extensions are activated and their serializers are
	// re-registered, ask Cocoon to deserialize each entry. Failures are
	// per-panel - one broken serializer doesn't block the others.
	use CommonLibrary::{Storage, Storage::Provider::Trait as _};

	const PANEL_STATE_KEY:&str = "__webview_panel_state__";

	match Environment.GetStorageValue(true, PANEL_STATE_KEY).await {
		Ok(Some(Stored)) => {
			match Stored.as_array() {
				Some(Entries) => {
					if !Entries.is_empty() {
						dev_log!(
							"cocoon",
							"[CocoonManagement] Restoring {} webview panel(s) \
							 from previous reload",
							Entries.len()
						);
					}

					for Entry in Entries {
						let ViewType =
							M!(Entry |> Key("viewType") |> Texted |> Or(""));

						if ViewType.is_empty() {
							continue;
						}

						let State = M!(Entry |> Key("state") |> Clone |> Null);

						let DeserializeMethod =
							"ExtHostWebviewPanels$deserializeWebviewPanel"
								.to_string();

						match crate::Vine::Client::SendRequest::Fn(
							SideCarID,
							DeserializeMethod,
							serde_json::json!([
								ViewType,
								serde_json::Value::Null,
								State
							]),
							5_000,
						)
						.await
						{
							Err(Error) => {
								dev_log!(
									"cocoon",
									"warn: [CocoonManagement] \
									 deserializeWebviewPanel({}) failed: {:?}",
									ViewType,
									Error
								);
							},

							Ok(_) => {},
						}
					}
				},

				None => {},
			}

			// Clear the cache so panels aren't re-restored on the NEXT
			// reload if the user didn't have them open this session.
			let _ = Environment
				.UpdateStorageValue(true, PANEL_STATE_KEY.to_string(), None)
				.await;
		},

		_ => {},
	}
}
