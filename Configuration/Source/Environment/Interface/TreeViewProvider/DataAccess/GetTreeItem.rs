//! # LibraryMountain::Environment::Interface::TreeViewProvider::DataAccess::GetTreeItem: tree-view item fetcher
//!
//! ## Contract
//!
//! - `Fn(<Env>, <ViewID>, <ElementHandle>) -> Result<Value,
//!   Error_Common::Enum>`: uses the native provider when present; otherwise
//!   reverse-calls the sidecar `$getTreeItem` with a 5 s timeout and returns
//!   the raw reply.
//! - Refuses an unknown view, or a view with neither native provider nor
//!   sidecar, with `TreeViewProviderNotFound`; RPC and native errors propagate
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not parse the proxied reply.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use serde_json::Value;

use crate::dev_log;

/// Gets the TreeItem for a given element.
///
/// Dispatches to the view's native provider when present, otherwise proxies
/// `$getTreeItem` to the view's sidecar.
///
/// # Errors
///
/// Returns `TreeViewProviderNotFound` when the view is unknown or has no
/// provider, and propagates native and RPC errors.
pub(in crate::Environment::Interface::TreeViewProvider) async fn Fn(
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
							return {
								let Eliminated:Arc<dyn IPC::Provider::Trait> =
									env.Require();

								Eliminated
							}
							.SendRequestToSideCar(
								side_car_id,
								format!(
									"{}$getTreeItem",
									Target::Enum::ExtHostTreeView
										.GetTargetPrefix()
								),
								serde_json::json!([
									view_identifier,
									element_handle
								]),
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
