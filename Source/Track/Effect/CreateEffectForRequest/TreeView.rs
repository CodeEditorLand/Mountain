//! # CreateEffectForRequest::TreeView: the tree-view methods
//!
//! ## What this is
//!
//! Every method under the `$tree:` prefix or the `tree.` prefix.
//!
//! ## What it refuses
//!
//! - A half-matched family: both the `$`-prefixed internal spelling and the
//!   dotted public one are claimed, so neither spelling falls through.

/// matches.
pub fn Matches(MethodName:&str) -> bool {
	MethodName.starts_with("$tree:") || MethodName.starts_with("tree.")
}

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	IPC::SkyEvent,
	TreeView,
	TreeView::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			str_at,
			string_at,
			val_at,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Creates effect.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"$tree:register" | "tree.register" => {
			crate::effect!(run_time, {
				let Parameters = Parameters.clone();

				let provider:Arc<dyn TreeView::Provider::Trait> =
					run_time.Environment.Require();

				let first = str_at(&Parameters, 0);

				let (ViewID, Options) = if Parameters.get(2).is_some() {
					let vid = Parameters
						.get(1)
						.and_then(Value::as_str)
						.unwrap_or(first)
						.to_string();

					let opts = val_at(&Parameters, 2);

					(vid, opts)
				} else {
					let vid = first.to_string();

					let opts = val_at(&Parameters, 1);

					(vid, opts)
				};

				dev_log!("tree-view", "[TreeView] register view={}", ViewID);

				let Result = provider
					.RegisterTreeDataProvider(ViewID.clone(), Options.clone())
					.await;

				dev_log!(
					"tree-view",
					"[TreeView] register view={} result={}",
					ViewID,
					if Result.is_ok() { "ok" } else { "err" }
				);

				if Result.is_ok() {
					match LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						SkyEvent::Enum::TreeViewCreate.AsStr(),
						json!({ "viewId": ViewID, "options": Options }),
					) {
						Err(Error) => {
							dev_log!(
								"tree-view",
								"warn: [TreeView] emit failed view={}: {}",
								ViewID,
								Error
							);
						},

						Ok(_) => {},
					}
				}

				Result.map(|_| json!(null)).map_err(|E| E.to_string())
			})
		},

		"tree.unregister" | "tree.dispose" => {
			crate::effect!(run_time, {
				let ViewID = string_at(&Parameters, 0);

				if ViewID.is_empty() {
					return Ok(json!(null));
				}

				dev_log!("tree-view", "[TreeView] unregister view={}", ViewID);

				let provider:Arc<dyn TreeView::Provider::Trait> =
					run_time.Environment.Require();

				let Result =
					provider.UnregisterTreeDataProvider(ViewID.clone()).await;

				if Result.is_ok() {
					match LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						SkyEvent::Enum::TreeViewDispose.AsStr(),
						json!({ "viewId": ViewID }),
					) {
						Err(Error) => {
							dev_log!(
								"tree-view",
								"warn: [TreeView] dispose emit failed \
								 view={}: {}",
								ViewID,
								Error
							);
						},

						Ok(_) => {},
					}
				}

				Result.map(|_| json!(null)).map_err(|E| E.to_string())
			})
		},

		// `treeView.reveal(element, options)` - extension asks Mountain to
		// scroll the native panel to a specific tree item. Previously only
		// existed in the Tauri IPC path (mod.rs), so Cocoon's gRPC
		// sendRequest("tree.reveal", ...) fell through to "Unknown method".
		"tree.reveal" => {
			crate::effect!(run_time, {
				let Payload = if Parameters.is_object() {
					Parameters.clone()
				} else {
					json!({
						"viewId": val_at(&Parameters, 0),
						"element": val_at(&Parameters, 1),
						"options": val_at(&Parameters, 2),
					})
				};

				match LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://tree-view/reveal",
					Payload,
				) {
					Err(Error) => {
						dev_log!(
							"tree-view",
							"warn: [TreeView] reveal emit failed: {}",
							Error
						);
					},

					Ok(_) => {},
				}

				Ok(json!(null))
			})
		},

		_ => None,
	}
}
