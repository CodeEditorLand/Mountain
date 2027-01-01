//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Resolve::HasResolve: tree resolve probe

/// Answers whether a tree view's provider implements `resolveTreeItem` by
/// sending `ExtHostTreeViews$hasResolve` and mirroring the result.
///
/// # Errors
///
/// Returns `Err` when the `viewId` argument is empty or names no registered
/// tree view (matching upstream `$hasResolve` throwing `NoTreeViewError`).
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
		return Err("tree:hasResolve requires viewId".to_string());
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

	let _ = Vine::Client::Connection::WaitForClientConnection::Fn(
		"cocoon-main",

		5000,
	)
	.await;

	let Answer = Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",

		"ExtHostTreeViews$hasResolve".to_string(),

		json!([ViewID]),

		5000,
	)
	.await
	.ok()
	.and_then(|Reply| {
		match Reply {
			Value::Bool(Flag) => Some(Flag),

			Value::Object(Object) => {
				Object.get("hasResolve").and_then(Value::as_bool)
			},

			_ => None,
		}
	})
	.unwrap_or(false);

	#[cfg(not(feature = "ReactorSurfaceState"))]
	let _ = RunTime
		.Environment
		.ApplicationState
		.Feature
		.TreeViews
		.ActiveTreeViews
		.update(&ViewID, |_, View| {
			View.HasResolve = Answer;
		});

	#[cfg(feature = "ReactorSurfaceState")]
	let _ = RunTime
		.Environment
		.ApplicationState
		.Feature
		.TreeViews
		.Update(&ViewID, move |_, View| {
			View.HasResolve = Answer;
		})
		.await;

	Ok(json!(Answer))
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::AppHandle;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
