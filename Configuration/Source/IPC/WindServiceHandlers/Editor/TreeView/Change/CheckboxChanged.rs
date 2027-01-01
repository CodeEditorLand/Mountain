//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Change::CheckboxChanged: tree checkbox mirror

/// Mirrors workbench checkbox toggles into `ActiveTreeViews` and forwards
/// `$treeView:checkboxChanged` to Cocoon.
///
/// # Errors
///
/// Returns `Err` when the `viewId` argument is empty or names no registered
/// tree view (matching upstream `$changeCheckboxState` throwing
/// `NoTreeViewError`).
pub async fn Fn(
	_ApplicationHandle:AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

	let ViewID = Payload
		.get("viewId")
		.or_else(|| Payload.get("treeViewId"))
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	if ViewID.is_empty() {
		return Err("tree:checkboxChanged requires viewId".to_string());
	}

	if !RunTime
		.Environment
		.ApplicationState
		.Feature
		.TreeViews
		.Contains(&ViewID)

	{
		return Err(format!(
			"TreeView provider not found for view ID '{}'",

			ViewID
		));
	}

	let Updates = Payload
		.get("updates")
		.or_else(|| Payload.get("checkboxUpdates"))
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	#[cfg(not(feature = "ReactorSurfaceState"))]
	let _ = RunTime
		.Environment
		.ApplicationState
		.Feature
		.TreeViews
		.ActiveTreeViews
		.update(&ViewID, |_, View| {
			for Update in &Updates {
				let Handle = Update
					.get("treeItemHandle")
					.or_else(|| Update.get("handle"))
					.and_then(Value::as_str)
					.unwrap_or("");

				if !Handle.is_empty() {
					let _ = View.CheckboxStates.insert(
						Handle.to_string(),

						Update
							.get("newState")
							.and_then(Value::as_bool)
							.unwrap_or(false),
					);
				}
			}
		});

	#[cfg(feature = "ReactorSurfaceState")]
	{
		let UpdatesForState = Updates.clone();

		let _ = RunTime
			.Environment
			.ApplicationState
			.Feature
			.TreeViews
			.Update(&ViewID, move |_, View| {
				for Update in &UpdatesForState {
					let Handle = Update
						.get("treeItemHandle")
						.or_else(|| Update.get("handle"))
						.and_then(Value::as_str)
						.unwrap_or("");

					if !Handle.is_empty() {
						let _ = View.CheckboxStates.insert(
							Handle.to_string(),

							Update
								.get("newState")
								.and_then(Value::as_bool)
								.unwrap_or(false),
						);
					}
				}
			})
			.await;
	}

	match Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),

		"$treeView:checkboxChanged".to_string(),

		json!({
			"checkboxUpdates": Updates,
			"viewId": ViewID,
		}),
	)
	.await
	{
		Ok(()) => Ok(json!({ "ok": true })),

		Err(Error) => {
			crate::IPC::DevLog::DebugOnce::Fn(
				"tree-view",

				&format!("checkbox-changed-error:{}", ViewID),

				&format!(
					"[TreeView] checkboxChanged error view={} err={:?}",

					ViewID, Error
				),
			);

			Ok(json!({ "ok": false }))
		},
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::AppHandle;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
