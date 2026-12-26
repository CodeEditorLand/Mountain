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
//!   persisted panel state. `active`, `panelOptions`, `title`, `webviewOptions`
//!   and `position` are carried from the persisted entry; absent or malformed
//!   fields fall back to `false`, `{}`, `""`, `{}` and `0` (mechanism:
//!   `RestorePayload`).
//! - Refuses entries without `viewType` by skipping them (mechanism: empty
//!   check / `continue`); per-panel failures are logged (mechanism: `match`);
//!   read failures and missing/non-array storage do nothing (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Does not restore panels when the storage read fails or the value is not an
//!   array.
//! - Clears the cache after any array read, even if some panels failed; a
//!   cache-clear failure is logged.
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

						match crate::Vine::Client::Dispatch::SendRequest::Fn(
							SideCarID,
							"webview.deserialize".to_string(),
							RestorePayload(
								Entry,
								uuid::Uuid::new_v4().to_string(),
								ViewType.to_string(),
							),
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
			if let Err(Error) = Environment
				.UpdateStorageValue(true, PanelStateKey.to_string(), None)
				.await
			{
				dev_log!(
					"cocoon",
					"warn: [CocoonManagement] failed to clear webview panel \
					 cache: {:?}",
					Error
				);
			}
		},

		_ => {},
	}
}

/// Builds one `webview.deserialize` request from a persisted panel entry,
/// preserving its options and applying neutral defaults for absent or
/// malformed fields.
fn RestorePayload(Entry:&Value, Handle:String, ViewType:String) -> Value {
	let Active = Entry.get("active").and_then(Value::as_bool).unwrap_or(false);

	let PanelOptions = Entry
		.get("panelOptions")
		.cloned()
		.filter(Value::is_object)
		.unwrap_or_else(|| json!({}));

	let Title =
		Entry.get("title").and_then(Value::as_str).unwrap_or("").to_string();

	let WebviewOptions = Entry
		.get("webviewOptions")
		.cloned()
		.filter(Value::is_object)
		.unwrap_or_else(|| json!({}));

	let Position = Entry
		.get("position")
		.cloned()
		.filter(|Each| !Each.is_null())
		.unwrap_or_else(|| json!(0));

	json!({
		"handle": Handle,
		"initData": {
			"active": Active,
			"panelOptions": PanelOptions,
			"state": M!(Entry |> Key("state") |> Clone |> Null),
			"title": Title,
			"webviewOptions": WebviewOptions,
		},
		"position": Position,
		"viewType": ViewType,
	})
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Proves persisted panel fields survive the deserialize payload and that
/// malformed entries fall back to neutral defaults.
#[cfg(test)]
mod Tests {
	use serde_json::json;

	use super::RestorePayload;

	/// Asserts persisted options, title, active flag and position are carried.
	#[test]
	fn PersistedPanelFieldsAreCarriedIntoDeserializePayload() {
		let Entry = json!({
			"active": true,
			"panelOptions": { "retainContextWhenHidden": true },
			"position": 2,
			"state": { "scroll": 12 },
			"title": "Preview",
			"viewType": "markdown.preview",
			"webviewOptions": { "enableScripts": true },
		});

		let Payload = RestorePayload(
			&Entry,
			"handle-1".to_string(),
			"markdown.preview".to_string(),
		);

		assert_eq!(Payload["handle"], json!("handle-1"));

		assert_eq!(Payload["viewType"], json!("markdown.preview"));

		assert_eq!(Payload["position"], json!(2));

		assert_eq!(Payload["initData"]["active"], json!(true));

		assert_eq!(
			Payload["initData"]["panelOptions"],
			json!({ "retainContextWhenHidden": true })
		);

		assert_eq!(
			Payload["initData"]["webviewOptions"],
			json!({ "enableScripts": true })
		);

		assert_eq!(Payload["initData"]["title"], json!("Preview"));

		assert_eq!(Payload["initData"]["state"], json!({ "scroll": 12 }));
	}

	/// Asserts absent or wrong-typed fields fall back to neutral defaults.
	#[test]
	fn MissingOrMalformedPanelFieldsFallBackToNeutralDefaults() {
		let Entry = json!({
			"active": "yes",
			"panelOptions": [1, 2],
			"position": null,
			"title": 7,
			"viewType": "x",
			"webviewOptions": "no",
		});

		let Payload = RestorePayload(&Entry, "h".to_string(), "x".to_string());

		assert_eq!(Payload["position"], json!(0));

		assert_eq!(Payload["initData"]["active"], json!(false));

		assert_eq!(Payload["initData"]["panelOptions"], json!({}));

		assert_eq!(Payload["initData"]["webviewOptions"], json!({}));

		assert_eq!(Payload["initData"]["title"], json!(""));

		assert_eq!(Payload["initData"]["state"], json!(null));
	}
}
