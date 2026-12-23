//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview: webview methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for the methods the generated
//!   `EffectClaims` table claims for `Webview`: `$resolveCustomEditor`, the
//!   `$webview:` prefix, the `webview.` prefix, and the MainThread webview
//!   methods (`$createWebviewPanel`, `$disposeWebview`, `$reveal`, `$setTitle`,
//!   `$setIconPath`, `$postMessage`, `$setHtml`, `$setOptions`,
//!   `$registerWebviewViewProvider`, `$unregisterWebviewViewProvider`,
//!   `$setWebviewViewTitle`, `$setWebviewViewDescription`,
//!   `$setWebviewViewBadge`, `$show`, `$registerSerializer`,
//!   `$unregisterSerializer`, `$registerCustomEditorProvider`,
//!   `$unregisterEditorProvider`) and their `$`-stripped wire spellings.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles the `$webview:`/`webview.` method family, the
//!   MainThread webview methods, `$resolveCustomEditor` and the
//!   `webview.customEditor.*` working-copy family (`create`, `resolve`,
//!   `dispose`, `save`, `saveAs`, `undo`, `redo`, `revert`, `disposeEdits`);
//!   returns `None` otherwise.
//! - The panel arms emit `sky://webview/<suffix>` and return `null`;
//!   `$resolveCustomEditor` calls the custom-editor provider and returns
//!   `null`. `$registerCustomEditorProvider`/`$unregisterEditorProvider` also
//!   record/remove the view type in `Environment::CustomEditorProvider` before
//!   emitting the Sky capability event; `webview.customEditor.*` calls the
//!   provider's create/resolve/dispose/save/save-as/undo/redo/revert/
//!   dispose-edits methods with the named payload Sky sends and returns their
//!   result. MainThread positional payloads are projected to the named keys Sky
//!   reads (`{ handle, viewType, title, options }`, `{ handle, title }`, `{
//!   handle, message }`, `{ handle, html }`, `{ handle, options }`, `{ viewId,
//!   options }`, `{ viewType, options }`).
//! - `$postMessage` / `postMessage` / `webview.postMessage` forward the
//!   ext-host buffer list (`buffers`, or `transfer`/`arrayBuffers`; base64
//!   strings, or positional arguments after the handle and message) on
//!   `sky://webview/post-message` as `{ handle, message, buffers }` (a named
//!   `webview.postMessage` payload passes through unchanged), so Sky can revive
//!   the binary payload; an absent positional buffer list is emitted as `[]`
//!   (never a synthesized buffer).
//! - `webview.registerView` / `webview.unregisterView`,
//!   `$registerWebviewViewProvider` / `$unregisterWebviewViewProvider` and
//!   `$registerSerializer` call the `Webview::Provider::Trait` defaults, so the
//!   provider handle and sidecar are stored in `Feature.Webviews` and the
//!   channel is emitted by the provider; `$registerSerializer` also forwards
//!   the ext-host `options` value (named `options` or positional index 1) as
//!   the trait's `Options` argument. `$unregisterSerializer` calls
//!   `UnregisterWebviewPanelSerializer`, which drops the stored serializer and
//!   emits `sky://webview/unregisterSerializer` with `{ known, providerHandle,
//!   viewType }`.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses an empty resource URI, an invalid URI or an empty webview handle
//!   in `$resolveCustomEditor` by returning `Err(String)` (mechanism: early
//!   `return Err` and `Url::parse`).
//!
//! ## Limits
//!
//! - Does not cover every method under the claimed prefixes; an unlisted
//!   `$webview:*` or `webview.*` method fails in the dispatcher.
//! - Does not report `LogSkyEmit` failures to the caller for the panel arms
//!   that emit directly (they log a warning and return `null`); the
//!   provider-backed registration arms propagate the provider error as
//!   `Err(String)`.
//! - Does not validate `view_type` in `$resolveCustomEditor`.
//! - Does not base64-encode `ArrayBuffer` values itself: the caller (Cocoon's
//!   `Relay.EncodeWebviewPostMessage`) must send base64 strings or byte arrays
//!   in `buffers`; `ArrayBuffer` values do not survive the JSON boundary.
//! - Does not interpret `Parameters` beyond object passthrough, first object
//!   argument, or a synthesized `{ method, handle, args, ... }` payload.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is a webview method.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Matches("Webview", MethodName)
}

use std::sync::Arc;

use Common::{
	CustomEditor,
	CustomEditor::Trait as _,
	Environment::Requires::Trait as _,
	Webview,
	Webview::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;
use url::Url;

use crate::{
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{StrAt, StringAt},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Returns a clone of the named field when `Parameters` is an object, or the
/// positional value at `Index` otherwise (`Null` when neither is present).
fn Field(Parameters:&Value, Name:&str, Index:usize) -> Value {
	match Parameters.get(Name) {
		Some(Value) => Value.clone(),

		None => Parameters.get(Index).cloned().unwrap_or(Value::Null),
	}
}

/// Returns a clone of the positional value at `Index`, or `Null`.
fn At(Parameters:&Value, Index:usize) -> Value {
	Parameters.get(Index).cloned().unwrap_or(Value::Null)
}

/// Returns the string at a named field or positional index, or `""`.
fn TextAt(Parameters:&Value, Name:&str, Index:usize) -> String {
	match Field(Parameters, Name, Index) {
		Value::String(Text) => Text,

		_ => String::new(),
	}
}

/// Reads a provider handle from a named `providerHandle`/`handle` field or a
/// scalar first positional argument; `0` asks the provider to mint one.
fn ProviderHandleOf(Parameters:&Value) -> u32 {
	let Named = Parameters
		.get("providerHandle")
		.or_else(|| Parameters.get("handle"))
		.or_else(|| Parameters.get("provider_handle"));

	let Raw = match Named {
		Some(Value) => Some(Value),

		None => {
			let Items = match Parameters.get("args") {
				Some(Value::Array(Items)) => Some(Items),

				_ => Parameters.as_array(),
			};

			Items.and_then(|Items| Items.first())
		},
	};

	match Raw {
		Some(Value::Number(Number)) => {
			Number
				.as_u64()
				.filter(|Value| *Value <= u64::from(u32::MAX))
				.map(|Value| Value as u32)
				.unwrap_or(0)
		},

		Some(Value::String(Text)) => Text.parse::<u32>().unwrap_or(0),

		_ => 0,
	}
}

/// Reads the options for a webview registration from a named `options` field
/// or positional index `Index` (unwrapping a named `args` array when present).
fn OptionsOf(Parameters:&Value, Index:usize) -> Value {
	if let Some(Options) = Parameters.get("options") {
		return Options.clone();
	}

	let Positional = match Parameters.get("args") {
		Some(Value::Array(Items)) => Some(Items),

		_ => Parameters.as_array(),
	};

	Positional
		.and_then(|Items| Items.get(Index).cloned())
		.unwrap_or(Value::Null)
}

/// Reads the Cocoon sidecar from a named `sidecar` field, defaulting to
/// `"cocoon-main"`.
fn SidecarOf(Parameters:&Value) -> String {
	Parameters
		.get("sidecar")
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| "cocoon-main".to_string())
}

/// Reads webview transfer buffers from a named `buffers`/`transfer`/
/// `arrayBuffers` field or from positional arguments after the handle and
/// message. Returns an empty array when no buffers are present.
fn WebviewBuffersOf(Parameters:&Value) -> Value {
	if let Some(Buffers) = Parameters
		.get("buffers")
		.or_else(|| Parameters.get("transfer"))
		.or_else(|| Parameters.get("arrayBuffers"))
	{
		return Buffers.clone();
	}

	let Positional = match Parameters.get("args") {
		Some(Value::Array(Items)) => Some(Items),

		_ => Parameters.as_array(),
	};

	match Positional {
		Some(Items) => Value::Array(Items.iter().skip(2).cloned().collect()),

		None => Value::Array(Vec::new()),
	}
}

/// Reads the view id for a webview view provider from a named
/// `viewId`/`viewType` field, a positional `[extensionData, viewType, ...]` or
/// `[handle, viewId]` array, or a named `args` array.
fn WebviewViewIDOf(Parameters:&Value) -> String {
	if let Some(ViewID) = Parameters
		.get("viewId")
		.or_else(|| Parameters.get("viewType"))
		.and_then(Value::as_str)
	{
		if !ViewID.is_empty() {
			return ViewID.to_string();
		}
	}

	let Positional = match Parameters.get("args") {
		Some(Value::Array(Items)) => Some(Items),

		_ => Parameters.as_array(),
	};

	if let Some(Items) = Positional {
		if let Some(Text) = Items.get(1).and_then(Value::as_str) {
			return Text.to_string();
		}

		if let Some(Text) = Items.first().and_then(Value::as_str) {
			return Text.to_string();
		}
	}

	String::new()
}

/// Reads the view id for a webview view-provider unregistration from a named
/// `viewId`/`viewType` field, a positional `[handle, viewId]` or `[viewType]`
/// array, or a named `args` array.
fn WebviewUnregisterViewIDOf(Parameters:&Value) -> String {
	if let Some(ViewID) = Parameters
		.get("viewId")
		.or_else(|| Parameters.get("viewType"))
		.and_then(Value::as_str)
	{
		if !ViewID.is_empty() {
			return ViewID.to_string();
		}
	}

	let Positional = match Parameters.get("args") {
		Some(Value::Array(Items)) => Some(Items),

		_ => Parameters.as_array(),
	};

	if let Some(Items) = Positional {
		if let Some(Text) = Items.get(1).and_then(Value::as_str) {
			if !Text.is_empty() {
				return Text.to_string();
			}
		}

		if let Some(Text) = Items.first().and_then(Value::as_str) {
			return Text.to_string();
		}
	}

	String::new()
}

/// Builds the effect for a webview method, or returns `None` when `MethodName`
/// is not matched.
///
/// The returned effect resolves to `null` or an error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		// Cocoon's `webview.registerView` / `webview.unregisterView` relay
		// spellings (and the stock `$registerWebviewViewProvider` positional
		// shape) go through the provider default so the handle is recorded in
		// `Feature.Webviews.ViewProviders` and emitted with the real handle.
		"webview.registerView" => {
			effect!(run_time, {
				let provider:Arc<dyn Webview::Provider::Trait> =
					run_time.Environment.Require();

				let ViewID = WebviewViewIDOf(&Parameters);

				let Options = OptionsOf(&Parameters, 2);

				let ProviderHandle = ProviderHandleOf(&Parameters);

				M!(provider
					.RegisterWebviewViewProvider(
						ViewID,

						ProviderHandle,

						SidecarOf(&Parameters),

						Some(Options)
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"webview.unregisterView" => {
			effect!(run_time, {
				let provider:Arc<dyn Webview::Provider::Trait> =
					run_time.Environment.Require();

				let ViewID = WebviewUnregisterViewIDOf(&Parameters);

				M!(provider
					.UnregisterWebviewViewProvider(ViewID)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// ---- Custom-editor working-copy effects (Sky -> Mountain -> Cocoon)
		// ---- Sky's custom-editor reviver and its `ICustomEditorModel` call
		// these through `DispatchFrontendCommand` instead of `cocoon:request`
		// so Mountain's `CustomEditorProvider` document mirror (phase, handle,
		// edits, dirty/save state) stays in sync with the ext host.
		"webview.customEditor.create"
		| "webview.customEditor.resolve"
		| "webview.customEditor.dispose"
		| "webview.customEditor.save"
		| "webview.customEditor.saveAs"
		| "webview.customEditor.undo"
		| "webview.customEditor.redo"
		| "webview.customEditor.revert"
		| "webview.customEditor.disposeEdits" => {
			let Method = MethodName.to_string();

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let ViewType = TextAt(&Parameters, "viewType", 0);

				let ResourceText = TextAt(&Parameters, "resource", 1);

				let Resource = match Url::parse(&ResourceText) {
					Ok(Url) => Url,

					Err(Error) => {
						return Err(format!(
							"{}: invalid resource URI '{}': {}",
							Method, ResourceText, Error
						));
					},
				};

				match Method.as_str() {
					"webview.customEditor.create" => {
						let BackupId = Parameters
							.get("backupId")
							.and_then(Value::as_str)
							.map(str::to_string);

						let UntitledDocumentData =
							Parameters.get("untitledDocumentData").cloned();

						run_time
							.Environment
							.CreateCustomEditorDocument(
								ViewType,
								Resource,
								BackupId,
								UntitledDocumentData,
							)
							.await
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.resolve" => {
						let Handle = TextAt(&Parameters, "handle", 2);

						let InitData = Field(&Parameters, "initData", 3);

						let Position = Parameters
							.get("position")
							.and_then(Value::as_u64)
							.unwrap_or(0)
							.min(u64::from(u32::MAX))
							as u32;

						run_time
							.Environment
							.ResolveCustomEditorDetailed(
								ViewType, Resource, Handle, InitData, Position,
							)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.dispose" => {
						run_time
							.Environment
							.DisposeCustomEditorDocument(ViewType, Resource)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.save" => {
						run_time
							.Environment
							.SaveCustomEditorDocument(ViewType, Resource)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.saveAs" => {
						let TargetText = TextAt(&Parameters, "target", 2);

						let Target = match Url::parse(&TargetText) {
							Ok(Url) => Url,

							Err(Error) => {
								return Err(format!(
									"{}: invalid target URI '{}': {}",
									Method, TargetText, Error
								));
							},
						};

						run_time
							.Environment
							.SaveCustomEditorDocumentAs(
								ViewType, Resource, Target,
							)
							.await
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.undo" => {
						let EditID = Parameters
							.get("editId")
							.and_then(Value::as_u64)
							.unwrap_or(0)
							.min(u64::from(u32::MAX))
							as u32;

						let IsDirty = Parameters
							.get("isDirty")
							.and_then(Value::as_bool)
							.unwrap_or(false);

						run_time
							.Environment
							.UndoCustomEditor(
								ViewType, Resource, EditID, IsDirty,
							)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.redo" => {
						let EditID = Parameters
							.get("editId")
							.and_then(Value::as_u64)
							.unwrap_or(0)
							.min(u64::from(u32::MAX))
							as u32;

						let IsDirty = Parameters
							.get("isDirty")
							.and_then(Value::as_bool)
							.unwrap_or(false);

						run_time
							.Environment
							.RedoCustomEditor(
								ViewType, Resource, EditID, IsDirty,
							)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.revert" => {
						run_time
							.Environment
							.RevertCustomEditor(ViewType, Resource)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.disposeEdits" => {
						let EditIDs = Parameters
							.get("editIds")
							.and_then(Value::as_array)
							.map(|Items| {
								Items
									.iter()
									.filter_map(Value::as_u64)
									.map(|Id| {
										Id.min(u64::from(u32::MAX)) as u32
									})
									.collect::<Vec<u32>>()
							})
							.unwrap_or_default();

						run_time
							.Environment
							.DisposeCustomEditorEdits(
								ViewType, Resource, EditIDs,
							)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					_ => Ok(json!(null)),
				}
			})
		},

		"$webview:create"
		| "webview.create"
		| "webview.setTitle"
		| "webview.setIconPath"
		| "webview.setHtml"
		| "webview.setOptions"
		| "webview.postMessage"
		| "webview.reveal"
		| "webview.dispose"
		| "webview.registerCustomEditor"
		| "webview.unregisterCustomEditor"
		| "webview.setViewTitle"
		| "webview.setViewDescription"
		| "webview.setViewBadge"
		| "webview.show" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			let Method = MethodName.to_string();

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Method = Method.clone();

				let RawSuffix = Method
					.trim_start_matches("$webview:")
					.trim_start_matches("webview.");

				let First = At(&Parameters, 0);

				let Second = At(&Parameters, 1);

				let Third = At(&Parameters, 2);

				// Legacy `webview.registerCustomEditor` /
				// `webview.unregisterCustomEditor` notifications also update
				// the provider registry so the `webview.customEditor.*` effects
				// can validate the view type.
				if RawSuffix == "registerCustomEditor"
					|| RawSuffix == "unregisterCustomEditor"
				{
					let ViewType = TextAt(&Parameters, "viewType", 1);

					if !ViewType.is_empty() {
						let provider:Arc<dyn CustomEditor::Trait> =
							run_time.Environment.Require();

						let Outcome = match RawSuffix {
							"registerCustomEditor" => {
								provider
									.RegisterCustomEditorProvider(
										ViewType.clone(),
										Parameters
											.get("options")
											.cloned()
											.unwrap_or_else(|| json!({})),
									)
									.await
							},

							_ => {
								provider
									.UnregisterCustomEditorProvider(
										ViewType.clone(),
									)
									.await
							},
						};

						if let Err(Error) = Outcome {
							return Err(format!(
								"{} failed: {:?}",
								Method, Error
							));
						}
					}
				}

				// Cocoon's `Protocol/Relay` sends the MainThread positional
				// argument arrays; the old proxy sent a named object. Project
				// both into the named payload Sky reads.
				let (EventName, Payload):(String, Value) = match RawSuffix {
					// Legacy named shape from Cocoon's old proxy. Flatten a
					// stock `initData` when present so the named shape also
					// carries the panel title and options.
					"create" if Parameters.is_object() => {
						let mut Object = match Parameters.clone() {
							Value::Object(Map) => Map,

							_ => serde_json::Map::new(),
						};

						if let Some(Value::Object(InitData)) =
							Parameters.get("initData")
						{
							if !Object.contains_key("title") {
								if let Some(Title) = InitData.get("title") {
									Object.insert(
										"title".to_string(),
										Title.clone(),
									);
								}
							}

							let mut Options = serde_json::Map::new();

							for Key in
								["panelOptions", "webviewOptions", "options"]
							{
								if let Some(Value::Object(Map)) =
									InitData.get(Key)
								{
									for (Name, Value) in Map {
										Options.insert(
											Name.clone(),
											Value.clone(),
										);
									}
								}
							}

							if !Options.is_empty() {
								Object.insert(
									"options".to_string(),
									Value::Object(Options),
								);
							}
						}

						(
							"sky://webview/create".to_string(),
							Value::Object(Object),
						)
					},

					// A named payload already carries the keys Sky reads; only
					// the suffix-to-channel aliases are needed.
					_ if Parameters.is_object() => {
						let Channel = match RawSuffix {
							"setViewTitle" | "setViewDescription"
							| "setViewBadge" => "sky://webview/updateView".to_string(),

							"show" => "sky://webview/reveal".to_string(),

							"setHtml" => "sky://webview/set-html".to_string(),

							"postMessage" => {
								"sky://webview/post-message".to_string()
							},

							Other => format!("sky://webview/{}", Other),
						};

						(Channel, Parameters)
					},

					// Stock `$createWebviewPanel(extensionData, handle,
					// viewType, initData, showOptions)`.
					"create"
						if First.is_object() && !Parameters.is_object() =>
					{
						let InitData = At(&Parameters, 3);

						let ShowOptions = At(&Parameters, 4);

						let ViewType = Third.as_str().unwrap_or("").to_string();

						let Title = match InitData.get("title") {
							Some(Value::String(Text)) => Text.clone(),

							_ => ViewType.clone(),
						};

						let mut Options = serde_json::Map::new();

						for Key in ["panelOptions", "webviewOptions", "options"]
						{
							if let Some(Value::Object(Map)) = InitData.get(Key)
							{
								for (Name, Value) in Map {
									Options.insert(Name.clone(), Value.clone());
								}
							}
						}

						(
							"sky://webview/create".to_string(),
							json!({
								"handle": Second,
								"viewType": ViewType,
								"title": Title,
								"options": Value::Object(Options),
								"preserveFocus": ShowOptions
									.get("preserveFocus")
									.and_then(Value::as_bool)
									.unwrap_or(false),
								"viewColumn": ShowOptions
									.get("viewColumn")
									.cloned()
									.unwrap_or(Value::Null),
								"iconPath": InitData
									.get("iconPath")
									.cloned()
									.unwrap_or(Value::Null),
								"extension": First,
							}),
						)
					},

					"create" => {
						(
							"sky://webview/create".to_string(),
							json!({
								"method": Method,
								"handle": First,
								"viewType": Second,
								"title": Third,
								"args": Parameters,
							}),
						)
					},

					// Stock `$registerWebviewViewProvider(extensionData,
					// viewType, options)`.
					"registerView" if First.is_object() => {
						(
							"sky://webview/registerView".to_string(),
							json!({
								"handle": Value::Null,
								"viewId": Second,
								"viewType": Second,
								"options": Third,
								"extension": First,
							}),
						)
					},

					"registerView" => {
						(
							"sky://webview/registerView".to_string(),
							json!({
								"handle": First,
								"viewId": Second,
								"options": Third,
								"args": Parameters,
							}),
						)
					},

					// Stock `$unregisterWebviewViewProvider(viewType)` sends
					// `[viewType]`; Cocoon's proxy sends `[handle, viewId]`.
					"unregisterView" => {
						let ViewID = match Second.as_str() {
							Some(Text) if !Text.is_empty() => Second.clone(),

							_ => {
								match First.is_object() {
									true => Value::Null,

									false => First.clone(),
								}
							},
						};

						(
							"sky://webview/unregisterView".to_string(),
							json!({ "handle": First, "viewId": ViewID }),
						)
					},

					"setViewTitle" => {
						(
							"sky://webview/updateView".to_string(),
							json!({ "handle": First, "title": Second }),
						)
					},

					"setViewDescription" => {
						(
							"sky://webview/updateView".to_string(),
							json!({ "handle": First, "description": Second }),
						)
					},

					"setViewBadge" => {
						(
							"sky://webview/updateView".to_string(),
							json!({ "handle": First, "badge": Second }),
						)
					},

					"show" => {
						(
							"sky://webview/reveal".to_string(),
							json!({
								"handle": First,
								"preserveFocus": Second
									.as_bool()
									.unwrap_or(false),
							}),
						)
					},

					"reveal" => {
						(
							"sky://webview/reveal".to_string(),
							json!({
								"handle": First,
								"preserveFocus": Second
									.get("preserveFocus")
									.and_then(Value::as_bool)
									.unwrap_or(false),
								"viewColumn": Second
									.get("viewColumn")
									.cloned()
									.unwrap_or(Value::Null),
							}),
						)
					},

					"dispose" => {
						(
							"sky://webview/dispose".to_string(),
							json!({ "panelId": First, "handle": First }),
						)
					},

					"setTitle" => {
						(
							"sky://webview/setTitle".to_string(),
							json!({ "handle": First, "title": Second }),
						)
					},

					"setIconPath" => {
						(
							"sky://webview/setIconPath".to_string(),
							json!({ "handle": First, "iconPath": Second }),
						)
					},

					"setHtml" => {
						(
							"sky://webview/set-html".to_string(),
							json!({ "handle": First, "html": Second }),
						)
					},

					"setOptions" => {
						(
							"sky://webview/setOptions".to_string(),
							json!({ "handle": First, "options": Second }),
						)
					},

					"postMessage" => {
						(
							"sky://webview/post-message".to_string(),
							json!({
								"handle": First,
								"message": Second,
								"buffers": WebviewBuffersOf(&Parameters),
							}),
						)
					},

					_ => {
						(
							format!("sky://webview/{}", RawSuffix),
							if Parameters.is_object() {
								Parameters
							} else {
								json!({
									"method": Method,
									"handle": First,
									"value": Second,
									"args": Parameters,
								})
							},
						)
					},
				};

				match LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					&EventName,
					&Payload,
				) {
					Err(Error) => {
						dev_log!(
							"ipc",
							"warn: [WebviewEffect] emit {} failed: {}",
							EventName,
							Error
						);
					},

					Ok(_) => {},
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// ---- MainThread webview panels: `$createWebviewPanel(extension,
		// handle, viewType, initData, showOptions)` ----
		"$createWebviewPanel" | "createWebviewPanel" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 1);

				let ViewType = TextAt(&Parameters, "viewType", 2);

				let InitData = Field(&Parameters, "initData", 3);

				let ShowOptions = Field(&Parameters, "showOptions", 4);

				let Title = match Parameters.get("title") {
					Some(Value::String(Text)) => Text.clone(),

					_ => {
						match InitData.get("title") {
							Some(Value::String(Text)) => Text.clone(),

							_ => ViewType.clone(),
						}
					},
				};

				// `panelOptions` carries `enableFindWidget` /
				// `retainContextWhenHidden`; `webviewOptions` carries
				// `enableScripts` / `enableForms` / `localResourceRoots`.
				// Sky reads one flat `options` object.
				let mut Options = serde_json::Map::new();

				for Key in ["panelOptions", "webviewOptions", "options"] {
					if let Some(Value::Object(Map)) = InitData.get(Key) {
						for (Name, Value) in Map {
							Options.insert(Name.clone(), Value.clone());
						}
					}
				}

				if let Some(Value::Object(Map)) = Parameters.get("options") {
					for (Name, Value) in Map {
						Options.insert(Name.clone(), Value.clone());
					}
				}

				let Payload = json!({
					"handle": Handle,
					"viewType": ViewType,
					"title": Title,
					"options": Value::Object(Options),
					"preserveFocus": ShowOptions
						.get("preserveFocus")
						.and_then(Value::as_bool)
						.unwrap_or(false),
					"viewColumn": ShowOptions
						.get("viewColumn")
						.cloned()
						.unwrap_or(Value::Null),
					"iconPath": InitData
						.get("iconPath")
						.cloned()
						.unwrap_or(Value::Null),
					"extension": At(&Parameters, 0),
				});

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/create",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit sky://webview/create \
						 failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// `$disposeWebview(handle)`
		"$disposeWebview" | "disposeWebview" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 0);

				let Payload = json!({
					"panelId": Handle,
					"handle": Handle,
				});

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/dispose",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit sky://webview/dispose \
						 failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// `$reveal(handle, showOptions)` and the webview-view `$show`.
		"$reveal" | "reveal" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 0);

				let ShowOptions = Field(&Parameters, "showOptions", 1);

				let PreserveFocus = ShowOptions
					.get("preserveFocus")
					.and_then(Value::as_bool)
					.or_else(|| {
						Parameters.get("preserveFocus").and_then(Value::as_bool)
					})
					.unwrap_or(false);

				let Payload = json!({
					"handle": Handle,
					"preserveFocus": PreserveFocus,
					"viewColumn": ShowOptions
						.get("viewColumn")
						.cloned()
						.unwrap_or(Value::Null),
				});

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/reveal",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit sky://webview/reveal \
						 failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// `$setTitle(handle, value)`
		"$setTitle" | "setTitle" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 0);

				let Title = Field(&Parameters, "title", 1);

				let Payload = json!({ "handle": Handle, "title": Title });

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/setTitle",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit sky://webview/setTitle \
						 failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// `$setIconPath(handle, value)`
		"$setIconPath" | "setIconPath" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 0);

				let IconPath = Field(&Parameters, "iconPath", 1);

				let Payload = json!({ "handle": Handle, "iconPath": IconPath });

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/setIconPath",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit \
						 sky://webview/setIconPath failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// `$setHtml(handle, value)`
		"$setHtml" | "setHtml" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 0);

				let HTML = match Field(&Parameters, "html", 1) {
					Value::String(Text) => Text,

					Value::Null => String::new(),

					Other => Other.to_string(),
				};

				let Payload = json!({ "handle": Handle, "html": HTML });

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/set-html",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit sky://webview/set-html \
						 failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// `$setOptions(handle, options)`
		"$setOptions" | "setOptions" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 0);

				let Options = Field(&Parameters, "options", 1);

				let Payload = json!({ "handle": Handle, "options": Options });

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/setOptions",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit sky://webview/setOptions \
						 failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// `$postMessage(handle, jsonMessage, ...buffers)`. The message and its
		// base64 `buffers` are forwarded as received; Sky revives the JSON
		// string payload and posts it (with ArrayBuffers) into the iframe.
		"$postMessage" | "postMessage" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 0);

				let Message = Field(&Parameters, "message", 1);

				let Payload = json!({
					"handle": Handle,
					"message": Message,
					"buffers": WebviewBuffersOf(&Parameters),
				});

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/post-message",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit \
						 sky://webview/post-message failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// ---- MainThread webview views ----
		// `$registerWebviewViewProvider(extensionData, viewType, options)`
		"$registerWebviewViewProvider" | "registerWebviewViewProvider" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let ViewID = WebviewViewIDOf(&Parameters);

				let Options = OptionsOf(&Parameters, 2);

				let provider:Arc<dyn Webview::Provider::Trait> =
					run_time.Environment.Require();

				M!(provider
					.RegisterWebviewViewProvider(
						ViewID,

						ProviderHandleOf(&Parameters),

						SidecarOf(&Parameters),

						Some(Options)
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// `$unregisterWebviewViewProvider(viewType)`
		"$unregisterWebviewViewProvider" | "unregisterWebviewViewProvider" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let ViewID = WebviewUnregisterViewIDOf(&Parameters);

				let provider:Arc<dyn Webview::Provider::Trait> =
					run_time.Environment.Require();

				M!(provider
					.UnregisterWebviewViewProvider(ViewID)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// `$setWebviewViewTitle(handle, value)`,
		// `$setWebviewViewDescription(handle, value)` and
		// `$setWebviewViewBadge(handle, value)` share the `updateView`
		// channel with a single named field.
		"$setWebviewViewTitle" | "setWebviewViewTitle" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 0);

				let Title = Field(&Parameters, "title", 1);

				let Payload = json!({ "handle": Handle, "title": Title });

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/updateView",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit \
						 sky://webview/updateView failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		"$setWebviewViewDescription" | "setWebviewViewDescription" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 0);

				let Description = Field(&Parameters, "description", 1);

				let Payload =
					json!({ "handle": Handle, "description": Description });

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/updateView",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit \
						 sky://webview/updateView failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		"$setWebviewViewBadge" | "setWebviewViewBadge" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 0);

				let Badge = Field(&Parameters, "badge", 1);

				let Payload = json!({ "handle": Handle, "badge": Badge });

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/updateView",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit \
						 sky://webview/updateView failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// `$show(handle, preserveFocus)`
		"$show" | "show" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = Field(&Parameters, "handle", 0);

				let PreserveFocus = Parameters
					.get("preserveFocus")
					.and_then(Value::as_bool)
					.or_else(|| Parameters.get(1).and_then(Value::as_bool))
					.unwrap_or(false);

				let Payload = json!({
					"handle": Handle,
					"preserveFocus": PreserveFocus,
				});

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/reveal",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit sky://webview/reveal \
						 failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// `$registerSerializer(viewType, options)` and
		// `$unregisterSerializer(viewType)`: the serializer handle is recorded
		// in `Feature.Webviews.Serializers`; registration goes through the
		// provider default (which emits `sky://webview/registerSerializer`),
		// unregistration drops the state and emits
		// `sky://webview/unregisterSerializer`.
		"$registerSerializer" | "registerSerializer" => {
			effect!(run_time, {
				let ViewType = TextAt(&Parameters, "viewType", 0);

				let Options = OptionsOf(&Parameters, 1);

				let provider:Arc<dyn Webview::Provider::Trait> =
					run_time.Environment.Require();

				M!(provider
					.RegisterWebviewPanelSerializer(
						ViewType,

						ProviderHandleOf(&Parameters),

						SidecarOf(&Parameters),

						Some(Options)
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$unregisterSerializer" | "unregisterSerializer" => {
			effect!(run_time, {
				let ViewType = TextAt(&Parameters, "viewType", 0);

				let provider:Arc<dyn Webview::Provider::Trait> =
					run_time.Environment.Require();

				M!(provider
					.UnregisterWebviewPanelSerializer(ViewType)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// ---- MainThread custom editors ----
		// `$registerCustomEditorProvider(extensionData, viewType, options,
		// capabilities, supportsMultipleEditorsPerDocument,
		// serializeBuffersForPostMessage)`
		"$registerCustomEditorProvider" | "registerCustomEditorProvider" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let ViewType = TextAt(&Parameters, "viewType", 1);

				let mut Options = match Field(&Parameters, "options", 2) {
					Value::Object(Map) => Map,

					_ => serde_json::Map::new(),
				};

				let SupportsMultiple = Parameters
					.get("supportsMultipleEditorsPerDocument")
					.and_then(Value::as_bool)
					.or_else(|| Parameters.get(4).and_then(Value::as_bool))
					.unwrap_or(false);

				Options.insert(
					"supportsMultipleEditorsPerDocument".to_string(),
					Value::Bool(SupportsMultiple),
				);

				let Capabilities = Field(&Parameters, "capabilities", 3);

				let Selector =
					Parameters.get("selector").cloned().unwrap_or(Value::Null);

				// Record the provider in Mountain's CustomEditorProvider
				// registry. Without this the registry stays empty and every
				// later custom-editor effect (create/resolve/save/undo/...)
				// fails `ValidateCustomEditorCall` with FeatureNotAvailable.
				{
					let provider:Arc<dyn CustomEditor::Trait> =
						run_time.Environment.Require();

					if let Err(Error) = provider
						.RegisterCustomEditorProvider(
							ViewType.clone(),
							Value::Object(Options.clone()),
						)
						.await
					{
						return Err(format!(
							"$registerCustomEditorProvider failed: {:?}",
							Error
						));
					}
				}

				let Payload = json!({
					"handle": ViewType,
					"viewType": ViewType,
					"options": Value::Object(Options),
					"capabilities": Capabilities,
					"selector": Selector,
					"extension": At(&Parameters, 0),
				});

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/registerCustomEditor",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit \
						 sky://webview/registerCustomEditor failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		// `$unregisterEditorProvider(viewType)`
		"$unregisterEditorProvider" | "unregisterEditorProvider" => {
			dev_log!(
				"ipc",
				"[WebviewEffect] dispatch-enter method={}",
				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let ViewType = TextAt(&Parameters, "viewType", 0);

				if !ViewType.is_empty() {
					let provider:Arc<dyn CustomEditor::Trait> =
						run_time.Environment.Require();

					if let Err(Error) = provider
						.UnregisterCustomEditorProvider(ViewType.clone())
						.await
					{
						return Err(format!(
							"$unregisterEditorProvider failed: {:?}",
							Error
						));
					}
				}

				let Payload =
					json!({ "handle": ViewType, "viewType": ViewType });

				if let Err(Error) = LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://webview/unregisterCustomEditor",
					&Payload,
				) {
					dev_log!(
						"ipc",
						"warn: [WebviewEffect] emit \
						 sky://webview/unregisterCustomEditor failed: {}",
						Error
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		"$resolveCustomEditor" | "resolveCustomEditor" => {
			effect!(run_time, {
				let provider:Arc<dyn CustomEditor::Trait> =
					run_time.Environment.Require();

				let view_type = StringAt(&Parameters, 0);

				let resource_uri_str = StrAt(&Parameters, 1);

				// Do not substitute a fallback path for a missing or
				// malformed URI: a silent swap would create a file on
				// every bad call, return success to Cocoon so the
				// extension never sees an error, and make every failure
				// show the same sentinel path in the log. Return `Err` so
				// the gRPC layer logs the real caller input.
				if resource_uri_str.is_empty() {
					dev_log!(
						"grpc",
						"warn: [$resolveCustomEditor] empty resource URI \
						 view_type={}",
						view_type
					);

					return Err(format!(
						"$resolveCustomEditor: empty resource URI for \
						 view_type={}",
						view_type
					));
				}

				let resource_uri =
					M!(Take_Ok(Url::parse(resource_uri_str), u, parse_err, {
						dev_log!(
							"grpc",
							"warn: [$resolveCustomEditor] invalid URI uri={} \
							 err={} view_type={}",
							resource_uri_str,
							parse_err,
							view_type
						);

						return Err(format!(
							"$resolveCustomEditor: invalid resource URI '{}': \
							 {}",
							resource_uri_str, parse_err
						));
					}));

				let webview_handle = StringAt(&Parameters, 2);

				if webview_handle.is_empty() {
					dev_log!(
						"grpc",
						"warn: [$resolveCustomEditor] empty webview handle \
						 uri={} view_type={}",
						resource_uri_str,
						view_type
					);

					return Err(format!(
						"$resolveCustomEditor: empty webview handle for \
						 view_type={} uri={}",
						view_type, resource_uri_str
					));
				}

				M!(provider
					.ResolveCustomEditor(
						view_type,

						resource_uri,

						webview_handle,
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		_ => None,
	}
}
