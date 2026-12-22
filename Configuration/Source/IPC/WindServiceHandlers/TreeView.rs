//! # LibraryMountain::IPC::WindServiceHandlers::TreeView: tree child lookup
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <RunTime>, <Arguments>) -> Result<Value,
//!   String>`: reads `viewId` and `treeItemHandle`, waits up to 5 s for the
//!   `cocoon-main` connection, sends `$provideTreeChildren` with a 15 s
//!   timeout, and returns the response.
//! - `MUST` coerce non-object/non-array responses and send errors to `{
//!   "items": [] }`.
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

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::AppHandle;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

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

	let Parameters = json!({
		"treeItemHandle": ItemHandle,
		"viewId": ViewID,
	});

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

		"$provideTreeChildren".to_string(),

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
				Value::Object(_) | Value::Array(_) => Ok(Value_),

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
