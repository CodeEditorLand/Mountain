//! # Mountain::RPC::CocoonService::TreeView::GetTreeChildren: fetches tree children
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<GetTreeChildrenResponse>,
//!   Status>`: resolves the provider by `ViewIDHandle::Fn(&Request.view_id)`,
//!   sends `$provideTreeChildren` to `"cocoon-main"` with `{handle,
//!   treeItemHandle, viewId}` and a 15 s timeout, maps `{items}` into proto
//!   `TreeItem`s (`handle`, `label`, `is_collapsed`, `icon`) and returns them.
//! - `MUST` return an empty item list when no provider is registered or the
//!   sidecar request fails or times out (mechanism: `match` returns `Ok` with
//!   empty `items`).
//!
//! ## Limits
//!
//! - Never returns `Err`: lookup, transport and timeout failures become empty
//!   item lists.
//! - Does not distinguish a timeout from a sidecar error or an empty tree.
//! - Drops non-string `handle`/`label`/`icon` values and non-boolean
//!   `isCollapsed` values to defaults (`""`, `false`).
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

	let Provider = Service
		.Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProvider(Handle);

	match Provider.is_none() {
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
		 Cocoon $provideTreeChildren",
		Request.view_id,
		Request.tree_item_handle
	);

	let Parameters = json!({
		"handle": Handle,
		"treeItemHandle": Request.tree_item_handle,
		"viewId": Request.view_id,
	});

	// 15 s timeout: matches the Wind path. Cold tree-view scans on a
	// multi-repo workspace (npm, gitlens) can exceed 5 s on first
	// expansion. Empty response is returned on real hang so callers
	// don't lock.
	let Reply = match SendRequest(
		"cocoon-main",
		"$provideTreeChildren".to_string(),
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

	let Items = M!(Reply
		|> Key("items")
		|> Listed
		|> Map(|A| A.clone())
		|> Default)
	.into_iter()
	.map(|Item| {
		let Handle = M!(Item |> Key("handle") |> Texted |> Or("") |> Genic);

		let Label = M!(Item |> Key("label") |> Texted |> Or("") |> Genic);

		let IsCollapsed =
			M!(Item |> Key("isCollapsed") |> Flagged |> Or(false));

		let Icon = M!(Item |> Key("icon") |> Texted |> Or("") |> Genic);

		TreeItem {
			handle:Handle,
			icon:Icon,
			is_collapsed:IsCollapsed,
			label:Label,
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
