//! # Mountain::Track::Effect::CreateEffectForRequest::TreeView: tree-view methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for the `$tree:` prefix and the
//!   `tree.` prefix.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `$tree:register`/`tree.register`,
//!   `tree.unregister`/`tree.dispose` and `tree.reveal`; returns `None`
//!   otherwise.
//! - `MUST` claim both the `$`-prefixed internal spelling and the dotted public
//!   spelling for register and unregister/dispose so neither falls through.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses a provider error by returning `Err(String)` (mechanism: `Result`
//!   mapped through `map_err`).
//!
//! ## Limits
//!
//! - Does not cover every method under the claimed prefixes; an unlisted
//!   `$tree:*` or `tree.*` method fails in the dispatcher.
//! - Does not report `LogSkyEmit` failures to the caller; `tree.reveal` returns
//!   `null` and register/unregister log a warning.
//! - Does not call the provider for an empty `ViewID` in unregister; it returns
//!   `null`.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is a tree-view method.
pub fn Matches(MethodName:&str) -> bool {

	MethodName.starts_with("$tree:") || MethodName.starts_with("tree.")
}

use std::sync::Arc;

use Common::{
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
		CreateEffectForRequest::Utilities::Params::{StrAt, StringAt, ValAt},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Builds the effect for a tree-view method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to `null` or an error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"$tree:register" | "tree.register" => {
			effect!(run_time, {
				let Parameters = Parameters.clone();

				let provider:Arc<dyn TreeView::Provider::Trait> =
					run_time.Environment.Require();

				let first = StrAt(&Parameters, 0);

				let (ViewID, Options) = if Parameters.get(2).is_some() {
					let vid = Parameters
						.get(1)
						.and_then(Value::as_str)
						.unwrap_or(first)
						.to_string();

					let opts = ValAt(&Parameters, 2);

					(vid, opts)
				} else {
					let vid = first.to_string();

					let opts = ValAt(&Parameters, 1);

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
			effect!(run_time, {
				let ViewID = StringAt(&Parameters, 0);

				if ViewID.is_empty() {
					return Store::Discard::Ack(Store::Discard::Reason::New(
						"Effect:TreeView",
					));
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
		// scroll the native panel to a specific tree item. Emits
		// `sky://tree-view/reveal` with the payload.
		"tree.reveal" => {
			effect!(run_time, {
				let Payload = if Parameters.is_object() {
					Parameters.clone()
				} else {
					json!({
						"viewId": ValAt(&Parameters, 0),
						"element": ValAt(&Parameters, 1),
						"options": ValAt(&Parameters, 2),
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

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:TreeView",
				))
			})
		},

		_ => None,
	}
}
