//! # LibraryMountain::ProcessManagement::CocoonManagement::Workspace::RestoreWebviewPanels: restore persisted panels
//!
//! ## Contract
//!
//! - `Fn(SideCarID: &str, Environment: &Arc<MountainEnvironment>)`: reads the
//!   `__webview_panel_state__` array from global storage, sends the vanilla
//!   `webview.deserialize` request with `{ handle, viewType, initData: {
//!   active, panelOptions, state, title, webviewOptions }, position }` for each
//!   entry with a non-empty `viewType` (5 s timeout), then clears the key. A
//!   fresh UUID is minted for `handle` and `initData.state` carries the
//!   persisted panel state.
//! - Refuses entries without `viewType` by skipping them (mechanism: empty
//!   check / `continue`); per-panel failures are logged (mechanism: `match`);
//!   read failures and missing/non-array storage do nothing (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Does not restore panels when the storage read fails or the value is not an
//!   array.
//! - Clears the cache after any array read, even if some panels failed.
//! - Does not await or report per-panel success.

/// Restores webview panels persisted before the previous reload and clears the
/// cache.
pub(crate) async fn Fn(SideCarID:&str, Environment:&Arc<MountainEnvironment>) {
	const PanelStateKey:&str = "__webview_panel_state__";

	// Webview panel restore: ask Cocoon to deserialize each persisted entry.
	// Failures are per-panel so one broken serializer does not block others.
	use Common::{Storage, Storage::Provider::Trait as _};

	match Environment.GetStorageValue(true, PanelStateKey).await {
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

						let RequestPayload = serde_json::json!({
							"handle": uuid::Uuid::new_v4().to_string(),
							"initData": {
								"active": false,
								"panelOptions": {},
								"state": State,
								"title": "",
								"webviewOptions": {},
							},
							"position": 0,
							"viewType": ViewType,
						});

						match crate::Vine::Client::Dispatch::SendRequest::Fn(
							SideCarID,
							"webview.deserialize".to_string(),
							RequestPayload,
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
				.UpdateStorageValue(true, PanelStateKey.to_string(), None)
				.await;
		},

		_ => {},
	}
}

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
