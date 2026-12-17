//! # Mountain::Environment::TreeViewProvider::DataAccess
//!
//! ## What this is
//!
//! Tree-view data fetchers: `get_children` and `get_tree_item` dispatch to a
//! native provider when `Provider` is set, else proxy to Cocoon via
//! `$getChildren` (10 s) / `$getTreeItem` (5 s).
//!
//! ## What it refuses
//!
//! - Unknown view or no native provider and no sidecar:
//!   `TreeViewProviderNotFound`; RPC errors propagate.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Error::Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use serde_json::Value;

use crate::{Environment::Utility, dev_log};

/// Gets the children for a given element.
/// Acts as a dispatcher to native or extension providers.
pub(super) async fn get_children(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	element_handle:Option<String>,
) -> Result<Vec<Value>, Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Getting children for view '{}', handle: {:?}",
		view_identifier,
		element_handle
	);

	let provider_info = env
		.ApplicationState
		.Feature
		.TreeViews
		.ActiveTreeViews
		.read(&view_identifier, |_, View| View.clone());

	match provider_info {
		Some(info) => {
			match info.Provider {
				Some(native_provider) => {
					// Case 1: Native Rust provider (e.g., File Explorer)
					return native_provider
						.GetChildren(view_identifier, element_handle)
						.await;
				},

				_ => {
					match info.SideCarIdentifier {
						Some(side_car_id) => {
							// Case 2: Proxied extension provider
							let ipc_provider:Arc<dyn IPC::Provider::Trait> =
								env.Require();

							let rpc_method = format!(
								"{}$getChildren",
								Target::Enum::ExtHostTreeView.GetTargetPrefix()
							);

							let rpc_params = serde_json::json!([
								view_identifier,
								element_handle
							]);

							let response = ipc_provider
								.SendRequestToSideCar(
									side_car_id,
									rpc_method,
									rpc_params,
									10000,
								)
								.await?;

							return serde_json::from_value::<Vec<Value>>(
								response,
							)
							.map_err(Common::Enum::from);
						},

						_ => {},
					}
				},
			}
		},

		None => {},
	}

	Err(Common::Enum::TreeViewProviderNotFound {
		ViewIdentifier:view_identifier,
	})
}

/// Gets the TreeItem for a given element.
/// Acts as a dispatcher to native or extension providers.
pub(super) async fn get_tree_item(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	element_handle:String,
) -> Result<Value, Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Getting item for view '{}', handle: {}",
		view_identifier,
		element_handle
	);

	let provider_info = env
		.ApplicationState
		.Feature
		.TreeViews
		.ActiveTreeViews
		.read(&view_identifier, |_, View| View.clone());

	match provider_info {
		Some(info) => {
			match info.Provider {
				Some(native_provider) => {
					return native_provider
						.GetTreeItem(view_identifier, element_handle)
						.await;
				},

				_ => {
					match info.SideCarIdentifier {
						Some(side_car_id) => {
							let ipc_provider:Arc<dyn IPC::Provider::Trait> =
								env.Require();

							let rpc_method = format!(
								"{}$getTreeItem",
								Target::Enum::ExtHostTreeView.GetTargetPrefix()
							);

							let rpc_params = serde_json::json!([
								view_identifier,
								element_handle
							]);

							return ipc_provider
								.SendRequestToSideCar(
									side_car_id,
									rpc_method,
									rpc_params,
									5000,
								)
								.await;
						},

						_ => {},
					}
				},
			}
		},

		None => {},
	}

	Err(Common::Enum::TreeViewProviderNotFound {
		ViewIdentifier:view_identifier,
	})
}
