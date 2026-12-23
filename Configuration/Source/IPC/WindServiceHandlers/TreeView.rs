//! # LibraryMountain::IPC::WindServiceHandlers::TreeView: tree child lookup
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <RunTime>, <Arguments>) -> Result<Value,
//!   String>`: reads `viewId` and `treeItemHandle`, waits up to 5 s for the
//!   `cocoon-main` connection, sends the vanilla
//!   `ExtHostTreeViews.$getChildren(viewId, [handle]?)` request (`$getChildren`
//!   with `[viewId]` or `[viewId, [treeItemHandle]]`) with a 15 s timeout, and
//!   returns `{ "items": [...] }` with each entry carrying the full vanilla
//!   TreeItem state: `handle`, raw `label` (string or `{label, highlights}`),
//!   `isCollapsed`, `collapsibleState`, `icon` (flattened to a string),
//!   `description`, `tooltip`, `contextValue`, `command`, `resourceUri`,
//!   `accessibilityInformation` and any other fields the provider returned.
//! - `MUST` accept both the vanilla `[[index, ...items]]` tuple reply (items
//!   carry `collapsibleState` and a string or `{label}` label) and a legacy
//!   `{items}` reply (items carry `isCollapsed` and a string label), and coerce
//!   non-object/non-array responses and send errors to `{ "items": [] }`
//!   (mechanism: `ItemsOf`, `LabelOf`, `IconOf`, `IsCollapsedOf`).
//! - Refuses an empty `viewId` when no view id is present (mechanism: `Result`
//!   via `Err`).
//! - Refuses send errors by logging once per view and returning an empty item
//!   list (mechanism: `match` + `DebugOnce`).
//!
//! ## Limits
//!
//! - Does not retry after the connection wait or request timeout.
//! - Does not surface provider errors to the caller.
//! - Does not use `ApplicationHandle` or `RunTime`.
//! - A `{light, dark}` icon pair is flattened to one string (`light`, then
//!   `dark`); `command`/`tooltip`/`resourceUri`/`accessibilityInformation` are
//!   passed through unvalidated. The removed legacy gRPC `GetTreeChildren`
//!   handler's `GetTreeChildrenResponse` message still carries only `handle`,
//!   `label`, `isCollapsed` and `icon`; the live path is the vanilla
//!   `ExtHostTreeViews.$getChildren` request.
//! - `CheckboxChanged(<ApplicationHandle>, <RunTime>, <Arguments>) ->
//!   Result<Value, String>`: reads `viewId` and `updates` (or
//!   `checkboxUpdates`), mirrors each `{ treeItemHandle, newState }` pair into
//!   `ActiveTreeViews[viewId].CheckboxStates`, and sends the
//!   `$treeView:checkboxChanged` notification to `cocoon-main` (Cocoon maps it
//!   to `ExtHostTreeViews.$changeCheckboxState(viewId, updates)`). Send errors
//!   are logged once per view and answered with `{ "ok": false }`.
//! - `HasResolve(<ApplicationHandle>, <RunTime>, <Arguments>) -> Result<Value,
//!   String>`: reads `viewId`, sends `ExtHostTreeViews$hasResolve(viewId)` (5 s
//!   timeout after the standard 5 s connection wait), records the boolean in
//!   `ActiveTreeViews[viewId].HasResolve`, and returns it. Transport failures
//!   answer `false`.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::AppHandle;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// Extracts the tree items from a vanilla tuple reply or a legacy `{items}`
/// reply.
fn ItemsOf(Reply:&Value) -> Vec<Value> {
	match Reply {
		Value::Array(Items) => {
			match Items.first() {
				Some(Value::Array(Tuple)) => {
					Tuple.iter().skip(1).cloned().collect()
				},

				Some(Value::Object(_)) => Items.clone(),

				_ => Vec::new(),
			}
		},

		Value::Object(Object) => {
			Object
				.get("items")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
		},

		_ => Vec::new(),
	}
}

/// Reads a tree item's string handle.
fn HandleOf(Item:&Value) -> String {
	Item.get("handle").and_then(Value::as_str).unwrap_or("").to_string()
}

/// Reads a tree item's label, accepting a string or a `{label}` object.
fn LabelOf(Item:&Value) -> String {
	match Item.get("label") {
		Some(Value::String(Text)) => Text.clone(),

		Some(Value::Object(Object)) => {
			Object
				.get("label")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Reads a tree item's icon, accepting a string or a `{light, dark}` object.
fn IconOf(Item:&Value) -> String {
	match Item.get("icon") {
		Some(Value::String(Text)) => Text.clone(),

		Some(Value::Object(Object)) => {
			Object
				.get("light")
				.or_else(|| Object.get("dark"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Reads a tree item's collapsed state from `isCollapsed` or the vanilla
/// `collapsibleState` (1 = collapsed).
fn IsCollapsedOf(Item:&Value) -> bool {
	if let Some(Collapsed) = Item.get("isCollapsed").and_then(Value::as_bool) {
		return Collapsed;
	}

	Item.get("collapsibleState").and_then(Value::as_u64) == Some(1)
}

/// Normalises one tree item to the wire shape the Sky renderer consumes while
/// keeping every extra field the ext-host provider returned.
fn ItemOf(Item:&Value) -> Value {
	let mut Object = match Item {
		Value::Object(Map) => Map.clone(),

		_ => serde_json::Map::new(),
	};

	let _ = Object.insert("handle".to_string(), json!(HandleOf(Item)));

	let _ =
		Object.insert("isCollapsed".to_string(), json!(IsCollapsedOf(Item)));

	// Flatten a `{light, dark}` icon pair to the string Sky's renderer reads;
	// other icon spellings pass through.
	if Object.contains_key("icon") {
		let _ = Object.insert("icon".to_string(), json!(IconOf(Item)));
	}

	// Keep a vanilla string or `{label, highlights}` label intact; only a
	// missing/unknown label falls back to the normalised string.
	if !matches!(
		Object.get("label"),
		Some(Value::String(_)) | Some(Value::Object(_))
	) {
		let _ = Object.insert("label".to_string(), json!(LabelOf(Item)));
	}

	// Synthesize the vanilla `collapsibleState` for legacy `{isCollapsed}`
	// replies so consumers that read only the vanilla field agree.
	if !Object.contains_key("collapsibleState") {
		let _ = Object.insert(
			"collapsibleState".to_string(),
			json!(if IsCollapsedOf(Item) { 1 } else { 0 }),
		);
	}

	Value::Object(Object)
}

/// Provides tree children for the requested view and item handle.
///
/// # Errors
///
/// Returns `Err` when the `viewId` argument is empty.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ViewID = M!(Arguments
		|> First
		|> Child("viewId")
		|> Clone
		|> Or_Else(|| M!(Arguments |> First |> Child(0) |> Clone))
		|> Map(|V| V.as_str().unwrap_or("").to_string())
		|> Default);

	let ItemHandle = M!(Arguments
		|> First
		|> Child("treeItemHandle")
		|> Clone
		|> Or_Else(|| M!(Arguments |> First |> Child(1) |> Clone))
		|> Map(|V| V.as_str().unwrap_or("").to_string())
		|> Default);

	dev_log!(
		"tree-view",
		"[TreeView] invoke:getChildren view={} parent={}",
		ViewID,
		ItemHandle
	);

	if ViewID.is_empty() {
		return Err("tree:getChildren requires viewId".to_string());
	}

	let Parameters = match ItemHandle.is_empty() {
		true => json!([ViewID.clone()]),

		false => json!([ViewID.clone(), [ItemHandle.clone()]]),
	};

	// Boot-race: the workbench's Explorer view fires `tree:getChildren` ~700
	// log lines before Cocoon's gRPC client finishes handshaking. Without
	// this wait the first call returns `ClientNotConnected`, the workbench
	// caches an empty list, and the Explorer never recovers without a manual
	// refresh. 5000 ms chosen from boot-trace observation.
	let _ =
		crate::Vine::Client::WaitForClientConnection::Fn("cocoon-main", 5000)
			.await;

	match crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"$getChildren".to_string(),
		Parameters,
		// 15000 ms: warm tree calls take 1-50 ms but cold scans can
		// blow well past 5 s on first activation (`npm` walks every
		// `package.json` in the workspace; `vscode.git` enumerates
		// every nested submodule). 5 s repeatedly tripped on multi-
		// repo workspaces like Land itself, so the panel rendered
		// empty until the user manually refreshed. Bumping to 15 s
		// keeps the upper bound bounded (renderer still receives
		// `{items:[]}` on real hang) while letting genuine cold
		// scans complete.
		15000,
	)
	.await
	{
		Ok(Value_) => {
			match &Value_ {
				Value::Object(_) | Value::Array(_) => {
					Ok(
						json!({ "items": ItemsOf(&Value_).iter().map(ItemOf).collect::<Vec<_>>() }),
					)
				},

				// Non-conforming shape: force to {items:[]} so the renderer
				// always has iterable data and avoids TypeError crashes.
				_ => Ok(json!({ "items": [] })),
			}
		},

		Err(Error) => {
			// Log first failure per view; silence repeats so the dev log
			// doesn't fill with identical lines while the user browses
			// nodes from a misbehaving extension.
			crate::IPC::DevLog::DebugOnce::Fn(
				"tree-view",
				&format!("get-children-error:{}", ViewID),
				&format!(
					"[TreeView] invoke:getChildren error view={} err={:?} \
					 (further occurrences silenced)",
					ViewID, Error
				),
			);

			Ok(json!({ "items": [] }))
		},
	}
}

/// Mirrors workbench checkbox toggles into `ActiveTreeViews` and forwards
/// `$treeView:checkboxChanged` to Cocoon.
///
/// # Errors
///
/// Returns `Err` when the `viewId` argument is empty.
pub async fn CheckboxChanged(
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

	let Updates = Payload
		.get("updates")
		.or_else(|| Payload.get("checkboxUpdates"))
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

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

				let NewState = Update
					.get("newState")
					.and_then(Value::as_bool)
					.unwrap_or(false);

				if !Handle.is_empty() {
					let _ = View
						.CheckboxStates
						.insert(Handle.to_string(), NewState);
				}
			}
		});

	let Notification = json!({
		"checkboxUpdates": Updates,
		"viewId": ViewID,
	});

	match crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"$treeView:checkboxChanged".to_string(),
		Notification,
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

/// Answers whether a tree view's provider implements `resolveTreeItem` by
/// sending `ExtHostTreeViews$hasResolve` and mirroring the result.
///
/// # Errors
///
/// Returns `Err` when the `viewId` argument is empty.
pub async fn HasResolve(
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

	let _ =
		crate::Vine::Client::WaitForClientConnection::Fn("cocoon-main", 5000)
			.await;

	let Answer = crate::Vine::Client::SendRequest::Fn(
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

	let _ = RunTime
		.Environment
		.ApplicationState
		.Feature
		.TreeViews
		.ActiveTreeViews
		.update(&ViewID, |_, View| {
			View.HasResolve = Answer;
		});

	Ok(json!(Answer))
}
