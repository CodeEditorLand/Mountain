//! # LibraryMountain::Track::Effect::CreateEffectForRequest::TreeView::CreateEffect: tree-view effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   handles `$tree:register`/`tree.register` (including
//!   `registerTreeDataProvider`), `tree.unregister`/`tree.dispose` (including
//!   `$tree:unregister`/`$tree:dispose`/`disposeTree`), `tree.reveal`/
//!   `$tree:reveal`, `$tree:refresh`/`tree.refresh`, `setMessage`, `setTitle`,
//!   `setBadge`, `resolveDropFileData` and `logResolveTreeNodeFailure`; returns
//!   `None` otherwise. The last two also accept their bare Relay spellings
//!   (`resolveDropFileData`, `logResolveTreeNodeFailure`).
//!   `$tree:resolveDropFileData` forwards `(destinationViewId, requestID,
//!   dataItemId)` to Sky on `sky://tree-view/resolveDropFileData` through
//!   `SendUserInterfaceRequest` and returns Sky's reply (`{ buffer: base64 }`
//!   or `null`).
//! - Register/unregister delegate wholly to `TreeView::Provider::Trait`: the
//!   provider stores/removes `ActiveTreeViews` and emits
//!   `sky://tree-view/create`/`dispose` once (this effect does not emit a
//!   second copy). `tree.reveal`/`$tree:reveal` normalize the positional
//!   `[viewId, itemHandle, options]` or object `{ viewId, itemHandle|handle|
//!   elementHandle|element, options }` shape and call
//!   `Provider::RevealTreeItem`, which emits `sky://tree-view/reveal` with `{
//!   viewId, itemHandle, options }`.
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
//! - Does not report provider emit failures to the caller; `tree.reveal` logs
//!   and returns `null`, and register/unregister propagate the provider error.
//! - Does not call the provider for an empty `ViewID` in unregister; it returns
//!   `null`.
//! - `$tree:resolveDropFileData` depends on Sky's request-id drop-file cache
//!   (`Bridge.ts` retains each `asFile()` entry until the drop settles); when
//!   Sky is unavailable or has no matching file the effect logs and answers
//!   `null`, which Cocoon turns into an ext-host `.buffer` failure rather than
//!   a byte payload.

/// Builds the effect for a tree-view method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to `null` or an error string.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"$tree:register"
		| "tree.register"
		| "$tree:registerTreeDataProvider"
		| "tree.registerTreeDataProvider" => {
			effect!(run_time, {
				let Parameters = Parameters.clone();

				let provider: Arc<
					dyn TreeView::Provider::TreeViewProviderTrait,
				> = run_time.Environment.Require();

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

				Result.map(|_| json!(null)).map_err(|E| E.to_string())
			})
		},

		"tree.unregister" | "tree.dispose" | "$tree:unregister"
		| "$tree:dispose" | "$tree:disposeTree" | "tree.disposeTree" => {
			effect!(run_time, {
				let ViewID = StringAt(&Parameters, 0);

				if ViewID.is_empty() {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:TreeView",
						),
					);
				}

				dev_log!("tree-view", "[TreeView] unregister view={}", ViewID);

				let provider: Arc<
					dyn TreeView::Provider::TreeViewProviderTrait,
				> = run_time.Environment.Require();

				let Result =
					provider.UnregisterTreeDataProvider(ViewID.clone()).await;

				Result.map(|_| json!(null)).map_err(|E| E.to_string())
			})
		},

		// `treeView.reveal(element, options)` - extension asks Mountain to
		// scroll the native panel to a specific tree item. The provider owns
		// the `sky://tree-view/reveal` emit so there is one payload shape.
		"tree.reveal" | "$tree:reveal" => {
			effect!(run_time, {
				let (ViewID, ItemHandle, Options) = if Parameters.is_object() {
					let Handle = Parameters
						.get("itemHandle")
						.or_else(|| Parameters.get("handle"))
						.or_else(|| Parameters.get("elementHandle"))
						.or_else(|| Parameters.get("element"))
						.map(|Element| {
							match Element {
								Value::String(Text) => Text.clone(),

								Value::Object(Object) => {
									Object
										.get("handle")
										.and_then(Value::as_str)
										.unwrap_or("")
										.to_string()
								},

								_ => String::new(),
							}
						})
						.unwrap_or_default();

					(
						Parameters
							.get("viewId")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string(),
						Handle,
						Parameters
							.get("options")
							.cloned()
							.unwrap_or(Value::Null),
					)
				} else {
					(
						StringAt(&Parameters, 0),
						StringAt(&Parameters, 1),
						ValAt(&Parameters, 2),
					)
				};

				let provider: Arc<
					dyn TreeView::Provider::TreeViewProviderTrait,
				> = run_time.Environment.Require();

				match provider.RevealTreeItem(ViewID, ItemHandle, Options).await
				{
					Err(Error) => {
						dev_log!(
							"tree-view",
							"warn: [TreeView] reveal emit failed: {}",
							Error
						);
					},

					Ok(_) => {},
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:TreeView",
					),
				)
			})
		},

		// MainThreadTreeViewsShape.$refresh(treeViewId, itemsToRefresh).
		"$tree:refresh" | "tree.refresh" => {
			effect!(run_time, {
				let ViewID = StringAt(&Parameters, 0);

				let Items = Parameters
					.get(1)
					.cloned()
					.filter(|Value_| !Value_.is_null());

				let provider: Arc<
					dyn TreeView::Provider::TreeViewProviderTrait,
				> = run_time.Environment.Require();

				provider
					.RefreshTreeView(ViewID, Items)
					.await
					.map(|_| json!(null))
					.map_err(|Error| Error.to_string())
			})
		},

		// MainThreadTreeViewsShape.$setMessage(treeViewId, message).
		"$tree:setMessage" | "tree.setMessage" => {
			effect!(run_time, {
				let ViewID = StringAt(&Parameters, 0);

				let Message = Parameters
					.get(1)
					.and_then(Value::as_str)
					.map(str::to_string);

				let provider: Arc<
					dyn TreeView::Provider::TreeViewProviderTrait,
				> = run_time.Environment.Require();

				provider
					.SetTreeViewMessage(ViewID, Message)
					.await
					.map(|_| json!(null))
					.map_err(|Error| Error.to_string())
			})
		},

		// MainThreadTreeViewsShape.$setTitle(treeViewId, title, description).
		"$tree:setTitle" | "tree.setTitle" => {
			effect!(run_time, {
				let ViewID = StringAt(&Parameters, 0);

				let Title = Parameters
					.get(1)
					.and_then(Value::as_str)
					.map(str::to_string);

				let Description = Parameters
					.get(2)
					.and_then(Value::as_str)
					.map(str::to_string);

				let provider: Arc<
					dyn TreeView::Provider::TreeViewProviderTrait,
				> = run_time.Environment.Require();

				provider
					.SetTreeViewTitle(ViewID, Title, Description)
					.await
					.map(|_| json!(null))
					.map_err(|Error| Error.to_string())
			})
		},

		// MainThreadTreeViewsShape.$setBadge(treeViewId, badge).
		"$tree:setBadge" | "tree.setBadge" => {
			effect!(run_time, {
				let ViewID = StringAt(&Parameters, 0);

				let Badge = Parameters
					.get(1)
					.cloned()
					.filter(|Value_| !Value_.is_null());

				let provider: Arc<
					dyn TreeView::Provider::TreeViewProviderTrait,
				> = run_time.Environment.Require();

				provider
					.SetTreeViewBadge(ViewID, Badge)
					.await
					.map(|_| json!(null))
					.map_err(|Error| Error.to_string())
			})
		},

		// Cocoon's Relay maps `MainThreadTreeViewsShape/$resolveDropFileData`
		// here with the positional arguments
		// `[destinationViewId, requestID, dataItemId]`. Forward them to Sky,
		// which retains the workbench `asFile()` entries for the drop request
		// and answers `{ buffer: base64 }` or `null`; Cocoon revives the base64
		// payload into a vanilla `VSBuffer` for the ext host.
		"$tree:resolveDropFileData"
		| "tree.resolveDropFileData"
		| "resolveDropFileData" => {
			effect!(run_time, {
				let (DestinationViewID, RequestID, DataItemID) =
					if Parameters.is_object() {
						(
							Parameters
								.get("destinationViewId")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string(),
							Parameters
								.get("requestID")
								.cloned()
								.unwrap_or(Value::Null),
							Parameters
								.get("dataItemId")
								.cloned()
								.unwrap_or(Value::Null),
						)
					} else {
						(
							StringAt(&Parameters, 0),
							Parameters.get(1).cloned().unwrap_or(Value::Null),
							Parameters.get(2).cloned().unwrap_or(Value::Null),
						)
					};

				let Payload = json!({
					"destinationViewId": DestinationViewID,
					"requestID": RequestID,
					"dataItemId": DataItemID,
				});

				match crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
					&run_time.Environment,

					SkyEvent::Enum::TreeViewResolveDropFileData.AsStr(),

					Payload,
				)
				.await
				{
					Ok(Result) => Ok(Result),

					Err(Error) => {
						dev_log!(
							"tree-view",

							"warn: [TreeView] resolveDropFileData did not \
							 answer: {:?}",
							Error
						);

						Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Effect:TreeView"))
					},
				}
			})
		},

		// Diagnostic hook from the extension host; acknowledged.
		"$tree:logResolveTreeNodeFailure"
		| "tree.logResolveTreeNodeFailure"
		| "logResolveTreeNodeFailure" => {
			effect!(_run_time, {
				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:TreeView",
					),
				)
			})
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	IPC::SkyEvent,
	TreeView,
	TreeView::Provider::TreeViewProviderTrait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			Text::{StrAt::Fn as StrAt, StringAt::Fn as StringAt},
			Value::ValAt::Fn as ValAt,
		},
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
	dev_log,
};
