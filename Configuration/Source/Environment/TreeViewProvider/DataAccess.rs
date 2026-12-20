//! # Mountain::Environment::TreeViewProvider::DataAccess: tree-view data fetchers
//!
//! ## Contract
//!
//! - `GetChildren(<Env>, <ViewId>, <ElementHandle>) -> Result<Vec<Value>,
//!   Error_Common::Enum>`: uses the view's native `Provider` when present;
//!   otherwise reverse-calls the sidecar `$getChildren` with a 10 s timeout and
//!   parses `Vec<Value>`.
//! - `GetTreeItem(<Env>, <ViewId>, <ElementHandle>) -> Result<Value,
//!   Error_Common::Enum>`: uses the native provider when present; otherwise
//!   reverse-calls the sidecar `$getTreeItem` with a 5 s timeout and returns
//!   the raw reply.
//! - Refuses an unknown view, or a view with neither native provider nor
//!   sidecar, with `TreeViewProviderNotFound`; RPC and native errors propagate
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The native provider's return value is passed through without parsing.
//! - `GetTreeItem` does not parse the proxied reply; `GetChildren` parses the
//!   proxied reply as `Vec<Value>` and returns a serde error otherwise.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use serde_json::Value;

use crate::{Environment::Utility, dev_log};

/// Gets the children for a given element.
///
/// Dispatches to the view's native provider when present, otherwise proxies
/// `$getChildren` to the view's sidecar.
///
/// # Errors
///
/// Returns `TreeViewProviderNotFound` when the view is unknown or has no
/// provider, and propagates native, RPC and reply-parse errors.
pub(super) async fn GetChildren(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	element_handle:Option<String>,
) -> Result<Vec<Value>, Error_Common::Enum> {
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
							.map_err(Error_Common::Enum::from);
						},

						_ => {},
					}
				},
			}
		},

		None => {},
	}

	Err(Error_Common::Enum::TreeViewProviderNotFound {
		ViewIdentifier:view_identifier,
	})
}

/// Gets the TreeItem for a given element.
///
/// Dispatches to the view's native provider when present, otherwise proxies
/// `$getTreeItem` to the view's sidecar.
///
/// # Errors
///
/// Returns `TreeViewProviderNotFound` when the view is unknown or has no
/// provider, and propagates native and RPC errors.
pub(super) async fn GetTreeItem(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	element_handle:String,
) -> Result<Value, Error_Common::Enum> {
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

	Err(Error_Common::Enum::TreeViewProviderNotFound {
		ViewIdentifier:view_identifier,
	})
}
