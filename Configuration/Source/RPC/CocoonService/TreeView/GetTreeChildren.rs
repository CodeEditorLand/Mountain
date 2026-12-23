//! # LibraryMountain::RPC::CocoonService::TreeView::GetTreeChildren: fetches tree children
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; any `sky://` emit in it remains listed in `SkyChannels.ts`
//!   `EmittedFrom` because that provenance is a syntactic scan.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<GetTreeChildrenResponse>,
//!   Status>`: resolves the provider by `ViewIDHandle::Fn(&Request.view_id)`,
//!   sends the vanilla `ExtHostTreeViews.$getChildren(viewId, [handle]?)`
//!   request (`$getChildren` with `[viewId]` or `[viewId, [treeItemHandle]]`)
//!   to `"cocoon-main"` with a 15 s timeout, adapts the vanilla `[[index,
//!   ...items]]` tuple reply (or a legacy `{items}` reply) into proto
//!   `TreeItem`s (`handle`, `label`, `is_collapsed`, `icon`) and returns them.
//! - `MUST` return an empty item list when no provider is registered or the
//!   sidecar request fails or times out (mechanism: `match` returns `Ok` with
//!   empty `items`).
//! - `MUST` accept both vanilla tree items (`collapsibleState` 0/1/2, label
//!   string or `{label}` object) and legacy `{items}` entries (`isCollapsed`,
//!   string label) (mechanism: `IsCollapsedOf`, `LabelOf`, `IconOf`).
//!
//! ## Limits
//!
//! - Never returns `Err`: lookup, transport and timeout failures become empty
//!   item lists.
//! - Does not distinguish a timeout from a sidecar error or an empty tree.
//! - Drops non-string `handle`/`label`/`icon` values and non-boolean
//!   `collapsibleState` values to defaults (`""`, `false`).
use serde_json::{Value, json};
use tonic::{Response, Status};
use Vine::{
	Client::SendRequest::Fn as SendRequest,
	Generated::{GetTreeChildrenRequest, GetTreeChildrenResponse, TreeItem},
};

use crate::{
	RPC::CocoonService::{CocoonServiceImpl, TreeView::ViewIDHandle},
	dev_log,
};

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

/// Fetches children for `Request.tree_item_handle` from the view's provider.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:GetTreeChildrenRequest,
) -> Result<Response<GetTreeChildrenResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] get_tree_children: view={}",
		Request.view_id
	);

	let Handle = ViewIDHandle::Fn(&Request.view_id);

	match Service
		.Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProvider(Handle)
		.is_none()
	{
		true => {
			dev_log!(
				"tree-view",
				"[TreeView] get-children view={} parent_handle={} - no \
				 provider registered",
				Request.view_id,
				Request.tree_item_handle
			);

			return Ok(Response::new(GetTreeChildrenResponse {
				items:Vec::new(),
			}));
		},

		false => {},
	}

	dev_log!(
		"tree-view",
		"[TreeView] get-children view={} parent_handle={} - forwarding to \
		 Cocoon $getChildren",
		Request.view_id,
		Request.tree_item_handle
	);

	let Parameters = match Request.tree_item_handle.is_empty() {
		true => json!([Request.view_id.clone()]),

		false => {
			json!([Request.view_id.clone(), [Request.tree_item_handle.clone()]])
		},
	};

	// 15 s timeout: matches the Wind path. Cold tree-view scans on a
	// multi-repo workspace (npm, gitlens) can exceed 5 s on first
	// expansion. Empty response is returned on real hang so callers
	// don't lock.
	let Reply = match SendRequest(
		"cocoon-main",
		"$getChildren".to_string(),
		Parameters,
		15000,
	)
	.await
	{
		Ok(Value_) => Value_,

		Err(Error) => {
			dev_log!(
				"tree-view",
				"[TreeView] get-children view={} error forwarding to Cocoon: \
				 {:?}",
				Request.view_id,
				Error
			);

			return Ok(Response::new(GetTreeChildrenResponse {
				items:Vec::new(),
			}));
		},
	};

	let Items = ItemsOf(&Reply)
		.into_iter()
		.map(|Item| {
			TreeItem {
				handle:HandleOf(&Item),

				icon:IconOf(&Item),

				is_collapsed:IsCollapsedOf(&Item),

				label:LabelOf(&Item),
			}
		})
		.collect::<Vec<TreeItem>>();

	dev_log!(
		"tree-view",
		"[TreeView] get-children view={} parent_handle={} children={}",
		Request.view_id,
		Request.tree_item_handle,
		Items.len()
	);

	Ok(Response::new(GetTreeChildrenResponse { items:Items }))
}
