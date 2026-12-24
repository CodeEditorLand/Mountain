//! # LibraryMountain::Environment::Interface::TreeViewProvider::DataAccess::GetChildren: tree-view child fetcher
//!
//! ## Contract
//!
//! - `Fn(<Env>, <ViewID>, <ElementHandle>) -> Result<Vec<Value>,
//!   Error_Common::Enum>`: uses the view's native `Provider` when present;
//!   otherwise reverse-calls the sidecar `$getChildren` with a 10 s timeout and
//!   parses `Vec<Value>`.
//! - Refuses an unknown view, or a view with neither native provider nor
//!   sidecar, with `TreeViewProviderNotFound`; RPC and native errors propagate
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The native provider's return value is passed through without parsing.
//! - The proxied reply is parsed as `Vec<Value>` and returns a serde error
//!   otherwise.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use serde_json::Value;

use crate::dev_log;

/// Gets the children for a given element.
///
/// Dispatches to the view's native provider when present, otherwise proxies
/// `$getChildren` to the view's sidecar.
///
/// # Errors
///
/// Returns `TreeViewProviderNotFound` when the view is unknown or has no
/// provider, and propagates native, RPC and reply-parse errors.
pub(in crate::Environment::Interface::TreeViewProvider) async fn Fn(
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

							return serde_json::from_value::<Vec<Value>>(
								{
									let Eliminated:Arc<
										dyn IPC::Provider::Trait,
									> = env.Require();

									Eliminated
								}
								.SendRequestToSideCar(
									side_car_id,
									format!(
										"{}$getChildren",
										Target::Enum::ExtHostTreeView
											.GetTargetPrefix()
									),
									serde_json::json!([
										view_identifier,
										element_handle
									]),
									10000,
								)
								.await?,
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
