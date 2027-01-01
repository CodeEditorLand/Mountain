//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::CreateEffect: webview effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   handles the `$webview:`/`webview.` method family, the MainThread webview
//!   methods, `$resolveCustomEditor` and the `webview.customEditor.*`
//!   working-copy family (`create`, `resolve`, `dispose`, `save`, `saveAs`,
//!   `undo`, `redo`, `revert`, `disposeEdits`, `resolveOutline`,
//!   `resolveNavigation`, `backup`, `revealSymbol`, `revealRange`, `captureViewState`,
//!   `restoreViewState`, `releaseViewState`, `disposeNavigation`); returns
//!   `None` otherwise.
//! - The full arm contract (channels, payload projection, provider registration
//!   and error behaviour) is stated on the parent `Webview` module; this leaf
//!   owns the `match`, and the shared readers/builders live in `super::Params`,
//!   `super::Payload` and `super::Event`.
//!
//! ## Limits
//!
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`).
//! - Does not cover every method under the claimed prefixes; an unlisted
//!   `$webview:*` or `webview.*` method fails in the dispatcher.

/// Builds the effect for a webview method, or returns `None` when `MethodName`
/// is not matched.
///
/// The returned effect resolves to `null` or an error string.
pub fn Fn<R:Runtime>(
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
				let provider:Arc<dyn Webview::Provider::WebviewProviderTrait> =
					run_time.Environment.Require();

				let ViewID =
					super::Params::WebviewViewIDOf::Fn(&Parameters, false);

				let Options = super::Params::OptionsOf::Fn(&Parameters, 2);

				let ProviderHandle =
					super::Params::ProviderHandleOf::Fn(&Parameters);

				M!(provider
					.RegisterWebviewViewProvider(
						ViewID,

						ProviderHandle,

						super::Params::SidecarOf::Fn(&Parameters),

						Some(Options)
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"webview.unregisterView" => {
			effect!(run_time, {
				let provider:Arc<dyn Webview::Provider::WebviewProviderTrait> =
					run_time.Environment.Require();

				let ViewID =
					super::Params::WebviewViewIDOf::Fn(&Parameters, true);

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
		| "webview.customEditor.disposeEdits"
		| "webview.customEditor.resolveOutline"
		| "webview.customEditor.resolveNavigation"
		| "webview.customEditor.backup" => {
			let Method = MethodName.to_string();

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let ViewType =
					super::Params::TextAt::Fn(&Parameters, "viewType", 0);

				let ResourceText =
					super::Params::TextAt::Fn(&Parameters, "resource", 1);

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
						let BackupID = Parameters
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

								BackupID,

								UntitledDocumentData,
							)
							.await
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.resolve" => {
						let Handle =
							super::Params::TextAt::Fn(&Parameters, "handle", 2);

						let InitData = super::Params::Field::Fn(
							&Parameters,

							"initData",

							3,
						);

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
						let TargetText =
							super::Params::TextAt::Fn(&Parameters, "target", 2);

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
							.get("editID")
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
							.get("editID")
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
							.get("editIDs")
							.and_then(Value::as_array)
							.map(|Items| {
								Items
									.iter()
									.filter_map(Value::as_u64)
									.map(|ID| {
										ID.min(u64::from(u32::MAX)) as u32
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

					"webview.customEditor.resolveOutline" => {
						let Handle =
							super::Params::TextAt::Fn(&Parameters, "handle", 2);

						run_time
							.Environment
							.ResolveCustomEditorOutline(
								ViewType, Resource, Handle,
							)
							.await
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.resolveNavigation" => {
						let Handle =
							super::Params::TextAt::Fn(&Parameters, "handle", 2);

						run_time
							.Environment
							.ResolveCustomTextEditorNavigation(
								ViewType, Resource, Handle,
							)
							.await
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.backup" => {
						run_time
							.Environment
							.BackupCustomEditorDocument(ViewType, Resource)
							.await
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					_ => {
						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:Webview",
							),
						)
					},
				}
			})
		},

		// ---- Custom-editor navigation and view-state effects (Sky ->
		// ---- Mountain -> Cocoon). Handle-only calls resolve their sidecar
		// ---- from the live document bound to the handle.
		"webview.customEditor.revealSymbol"
		| "webview.customEditor.revealRange"
		| "webview.customEditor.captureViewState"
		| "webview.customEditor.restoreViewState"
		| "webview.customEditor.releaseViewState"
		| "webview.customEditor.disposeNavigation" => {
			let Method = MethodName.to_string();

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle =
					super::Params::TextAt::Fn(&Parameters, "handle", 0);

				match Method.as_str() {
					"webview.customEditor.revealSymbol" => {
						let Version = NumberAt(&Parameters, "version", 1);

						let Symbol = match Parameters.get("symbol") {
							Some(Value) => NumberValue(Value),

							None => {
								match Parameters.get("id") {
									Some(Value) => NumberValue(Value),

									None => NumberAt(&Parameters, "symbol", 2),
								}
							},
						};

						let PreserveFocus =
							FlagAt(&Parameters, "preserveFocus", 3);

						run_time
							.Environment
							.RevealCustomEditorOutlineSymbol(
								Handle,

								Version,

								Symbol,

								PreserveFocus,
							)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.revealRange" => {
						let Range =
							super::Params::Field::Fn(&Parameters, "range", 1);

						let Selection = super::Params::Field::Fn(
							&Parameters,

							"selection",

							2,
						);

						let PreserveFocus =
							FlagAt(&Parameters, "preserveFocus", 3);

						run_time
							.Environment
							.RevealCustomTextEditorRange(
								Handle,

								Range,

								Selection,

								PreserveFocus,
							)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.captureViewState" => {
						let StateID = NumberAt(&Parameters, "stateID", 1);

						run_time
							.Environment
							.CaptureCustomTextEditorViewState(Handle, StateID)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.restoreViewState" => {
						let StateID = NumberAt(&Parameters, "stateID", 1);

						run_time
							.Environment
							.RestoreCustomTextEditorViewState(Handle, StateID)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.releaseViewState" => {
						let StateID = NumberAt(&Parameters, "stateID", 1);

						run_time
							.Environment
							.ReleaseCustomTextEditorViewState(Handle, StateID)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					"webview.customEditor.disposeNavigation" => {
						run_time
							.Environment
							.DisposeCustomTextEditorNavigation(Handle)
							.await
							.map(|_| json!(null))
							.map_err(|Error| {
								format!("{} failed: {:?}", Method, Error)
							})
					},

					_ => {
						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:Webview",
							),
						)
					},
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

				let First = super::Params::At::Fn(&Parameters, 0);

				let Second = super::Params::At::Fn(&Parameters, 1);

				let Third = super::Params::At::Fn(&Parameters, 2);

				// Legacy `webview.registerCustomEditor` /
				// `webview.unregisterCustomEditor` notifications also update
				// the provider registry so the `webview.customEditor.*` effects
				// can validate the view type.
				if RawSuffix == "registerCustomEditor"
					|| RawSuffix == "unregisterCustomEditor"
				{
					let ViewType =
						super::Params::TextAt::Fn(&Parameters, "viewType", 1);

					if !ViewType.is_empty() {
						let provider:Arc<dyn CustomEditor::ContractCustomEditor> =
							run_time.Environment.Require();

						let Outcome = match RawSuffix {
							"registerCustomEditor" => {
								let Capabilities = super::Params::Field::Fn(
									&Parameters,

									"capabilities",

									3,
								);

								let mut StoredOptions = Parameters
									.get("options")
									.cloned()
									.unwrap_or_else(|| json!({}));

								if let Some(Object) =
									StoredOptions.as_object_mut()

								{
									Object.insert(
										"capabilities".to_string(),

										Capabilities,
									);
								}

								provider
									.RegisterCustomEditorProvider(
										ViewType.clone(),

										StoredOptions,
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

							let Options = super::Payload::PanelOptionsOf::Fn(
								&Value::Object(InitData.clone()),

								None,
							);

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
						let InitData = super::Params::At::Fn(&Parameters, 3);

						let ShowOptions = super::Params::At::Fn(&Parameters, 4);

						let ViewType = Third.as_str().unwrap_or("").to_string();

						(
							"sky://webview/create".to_string(),

							super::Payload::PanelCreatePayload::Fn(
								First,

								Second,

								ViewType,

								&InitData,

								&ShowOptions,

								None,
							),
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

							json!({ "panelID": First, "handle": First }),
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
								"buffers": super::Params::WebviewBuffersOf::Fn(&Parameters),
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

				super::Event::EmitWebviewEvent::Fn(
					&run_time, &EventName, Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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

				let Handle = super::Params::Field::Fn(&Parameters, "handle", 1);

				let ViewType =
					super::Params::TextAt::Fn(&Parameters, "viewType", 2);

				let InitData =
					super::Params::Field::Fn(&Parameters, "initData", 3);

				let ShowOptions =
					super::Params::Field::Fn(&Parameters, "showOptions", 4);

				let mut InitData = match InitData {
					Value::Object(_) => InitData,

					_ => json!({}),
				};

				if let Some(Title) = Parameters.get("title") {
					if let Some(Object) = InitData.as_object_mut() {
						Object.insert("title".to_string(), Title.clone());
					}
				}

				let Payload = super::Payload::PanelCreatePayload::Fn(
					super::Params::At::Fn(&Parameters, 0),

					Handle,

					ViewType,

					&InitData,

					&ShowOptions,

					Parameters.get("options"),
				);

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/create",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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

				let Handle = super::Params::Field::Fn(&Parameters, "handle", 0);

				let Payload = json!({
					"panelID": Handle,
					"handle": Handle,
				});

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/dispose",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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

				let Handle = super::Params::Field::Fn(&Parameters, "handle", 0);

				let ShowOptions =
					super::Params::Field::Fn(&Parameters, "showOptions", 1);

				let PreserveFocus = ShowOptions
					.get("preserveFocus")
					.and_then(Value::as_bool)
					.or_else(|| {
						Parameters.get("preserveFocus").and_then(Value::as_bool)
					})
					.unwrap_or(false);

				let Payload = super::Payload::RevealPayload::Fn(
					Handle,

					PreserveFocus,

					ShowOptions
						.get("viewColumn")
						.cloned()
						.unwrap_or(Value::Null),
				);

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/reveal",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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

				let Handle = super::Params::Field::Fn(&Parameters, "handle", 0);

				let Title = super::Params::Field::Fn(&Parameters, "title", 1);

				let Payload = json!({ "handle": Handle, "title": Title });

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/setTitle",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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

				let Handle = super::Params::Field::Fn(&Parameters, "handle", 0);

				let IconPath =
					super::Params::Field::Fn(&Parameters, "iconPath", 1);

				let Payload = json!({ "handle": Handle, "iconPath": IconPath });

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/setIconPath",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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

				let Handle = super::Params::Field::Fn(&Parameters, "handle", 0);

				let HTML =
					match super::Params::Field::Fn(&Parameters, "html", 1) {
						Value::String(Text) => Text,

						Value::Null => String::new(),

						Other => Other.to_string(),
					};

				let Payload = json!({ "handle": Handle, "html": HTML });

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/set-html",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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

				let Handle = super::Params::Field::Fn(&Parameters, "handle", 0);

				let Options =
					super::Params::Field::Fn(&Parameters, "options", 1);

				let Payload = json!({ "handle": Handle, "options": Options });

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/setOptions",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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

				let Handle = super::Params::Field::Fn(&Parameters, "handle", 0);

				let Message =
					super::Params::Field::Fn(&Parameters, "message", 1);

				let Payload = json!({
					"handle": Handle,
					"message": Message,
					"buffers": super::Params::WebviewBuffersOf::Fn(&Parameters),
				});

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/post-message",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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

				let ViewID =
					super::Params::WebviewViewIDOf::Fn(&Parameters, false);

				let Options = super::Params::OptionsOf::Fn(&Parameters, 2);

				let provider:Arc<dyn Webview::Provider::WebviewProviderTrait> =
					run_time.Environment.Require();

				M!(provider
					.RegisterWebviewViewProvider(
						ViewID,

						super::Params::ProviderHandleOf::Fn(&Parameters),

						super::Params::SidecarOf::Fn(&Parameters),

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

				let ViewID =
					super::Params::WebviewViewIDOf::Fn(&Parameters, true);

				let provider:Arc<dyn Webview::Provider::WebviewProviderTrait> =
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
		"$setWebviewViewTitle"
		| "setWebviewViewTitle"
		| "$setWebviewViewDescription"
		| "setWebviewViewDescription"
		| "$setWebviewViewBadge"
		| "setWebviewViewBadge" => {
			let FieldName = match MethodName {
				"$setWebviewViewDescription" | "setWebviewViewDescription" => {
					"description"
				},

				"$setWebviewViewBadge" | "setWebviewViewBadge" => "badge",

				_ => "title",
			};

			dev_log!(
				"ipc",

				"[WebviewEffect] dispatch-enter method={}",

				MethodName
			);

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Handle = super::Params::Field::Fn(&Parameters, "handle", 0);

				let Value_ =
					super::Params::Field::Fn(&Parameters, FieldName, 1);

				let mut Payload = serde_json::Map::new();

				Payload.insert("handle".to_string(), Handle);

				Payload.insert(FieldName.to_string(), Value_);

				let Payload = Value::Object(Payload);

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/updateView",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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

				let Handle = super::Params::Field::Fn(&Parameters, "handle", 0);

				let PreserveFocus = Parameters
					.get("preserveFocus")
					.and_then(Value::as_bool)
					.or_else(|| Parameters.get(1).and_then(Value::as_bool))
					.unwrap_or(false);

				let Payload = super::Payload::RevealPayload::Fn(
					Handle,

					PreserveFocus,

					Value::Null,
				);

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/reveal",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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
				let ViewType =
					super::Params::TextAt::Fn(&Parameters, "viewType", 0);

				let Options = super::Params::OptionsOf::Fn(&Parameters, 1);

				let provider:Arc<dyn Webview::Provider::WebviewProviderTrait> =
					run_time.Environment.Require();

				M!(provider
					.RegisterWebviewPanelSerializer(
						ViewType,

						super::Params::ProviderHandleOf::Fn(&Parameters),

						super::Params::SidecarOf::Fn(&Parameters),

						Some(Options)
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$unregisterSerializer" | "unregisterSerializer" => {
			effect!(run_time, {
				let ViewType =
					super::Params::TextAt::Fn(&Parameters, "viewType", 0);

				let provider:Arc<dyn Webview::Provider::WebviewProviderTrait> =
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

				let ViewType =
					super::Params::TextAt::Fn(&Parameters, "viewType", 1);

				let mut Options =
					match super::Params::Field::Fn(&Parameters, "options", 2) {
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

				let Capabilities =
					super::Params::Field::Fn(&Parameters, "capabilities", 3);

				let Selector =
					Parameters.get("selector").cloned().unwrap_or(Value::Null);

				// Record the provider in Mountain's CustomEditorProvider
				// registry. Without this the registry stays empty and every
				// later custom-editor effect (create/resolve/save/undo/...)
				// fails `ValidateCustomEditorCall` with FeatureNotAvailable.
				// The capability flags are stored with the options so the
				// `resolveOutline`/`resolveNavigation` effects can validate
				// providers that advertise them; the emitted Sky payload keeps
				// the original options shape.
				{
					let provider:Arc<dyn CustomEditor::ContractCustomEditor> =
						run_time.Environment.Require();

					let mut StoredOptions = Options.clone();

					StoredOptions.insert(
						"capabilities".to_string(),

						Capabilities.clone(),
					);

					if let Err(Error) = provider
						.RegisterCustomEditorProvider(
							ViewType.clone(),

							Value::Object(StoredOptions),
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
					"extension": super::Params::At::Fn(&Parameters, 0),
				});

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/registerCustomEditor",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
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

				let ViewType =
					super::Params::TextAt::Fn(&Parameters, "viewType", 0);

				if !ViewType.is_empty() {
					let provider:Arc<dyn CustomEditor::ContractCustomEditor> =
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

				super::Event::EmitWebviewEvent::Fn(
					&run_time,

					"sky://webview/unregisterCustomEditor",

					Payload,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Webview",
					),
				)
			})
		},

		"$resolveCustomEditor" | "resolveCustomEditor" => {
			effect!(run_time, {
				let (view_type, resource_uri_str, webview_handle) =
					if Parameters.is_object() {
						(
							super::Params::TextAt::Fn(
								&Parameters,

								"viewType",

								0,
							),

							super::Params::TextAt::Fn(
								&Parameters,

								"resource",

								1,
							),

							super::Params::TextAt::Fn(&Parameters, "handle", 2),
						)
					} else {
						(
							StringAt(&Parameters, 0),

							StrAt(&Parameters, 1).to_string(),

							StringAt(&Parameters, 2),
						)
					};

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
					M!(Take_Ok(Url::parse(&resource_uri_str), u, parse_err, {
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

				// Forward the optional `initData`/`position` when the caller
				// supplies them; the ext-host `$resolveCustomEditor` otherwise
				// receives the provider's minimal default init data.
				let InitData =
					super::Params::Field::Fn(&Parameters, "initData", 3);

				let Position = Parameters
					.get("position")
					.and_then(Value::as_u64)
					.or_else(|| Parameters.get(4).and_then(Value::as_u64))
					.unwrap_or(0)
					.min(u64::from(u32::MAX))

					as u32;

				run_time
					.Environment
					.ResolveCustomEditorDetailed(
						view_type,

						resource_uri,

						webview_handle,

						InitData,

						Position,
					)
					.await
					.map(|_| json!(null))
					.map_err(|Error| {
						format!("$resolveCustomEditor failed: {:?}", Error)
					})
			})
		},

		_ => None,
	}
}

/// Converts a JSON number to a saturating `u32`, or `0` when not a number.
fn NumberValue(Value:&Value) -> u32 {

	Value.as_u64().unwrap_or(0).min(u64::from(u32::MAX)) as u32
}

/// Reads a named or positional non-negative integer, or `0`.
fn NumberAt(Parameters:&Value, Name:&str, Index:usize) -> u32 {

	NumberValue(&super::Params::Field::Fn(Parameters, Name, Index))
}

/// Reads a named or positional boolean flag, or `false`.
fn FlagAt(Parameters:&Value, Name:&str, Index:usize) -> bool {

	Parameters
		.get(Name)
		.and_then(Value::as_bool)
		.or_else(|| Parameters.get(Index).and_then(Value::as_bool))
		.unwrap_or(false)
}

#[cfg(test)]
mod Test {
	#[test]
	fn PanelOptionsOf_Flattens_Option_Groups_And_Overlays_Extra() {
		let InitData = json!({
			"options": { "enableForms": false },
			"panelOptions": { "retainContextWhenHidden": true },
			"webviewOptions": { "enableScripts": true },
		});

		let Options = PanelOptionsOf(
			&InitData,

			Some(&json!({ "enableScripts": false, "localResourceRoots": [] })),
		);

		assert_eq!(Options.get("retainContextWhenHidden"), Some(&json!(true)));

		assert_eq!(Options.get("enableForms"), Some(&json!(false)));

		assert_eq!(Options.get("enableScripts"), Some(&json!(false)));

		assert_eq!(Options.get("localResourceRoots"), Some(&json!([])));
	}

	#[test]
	fn WebviewViewIDOf_Reads_Named_Positional_And_Empty_Second() {
		assert_eq!(
			WebviewViewIDOf(&json!({ "viewId": "named" }), true),

			"named"
		);

		assert_eq!(WebviewViewIDOf(&json!(["ext", "second"]), true), "second");

		// Registration keeps an explicit empty second so the provider refuses
		// it; unregistration falls through to the first element.
		assert_eq!(WebviewViewIDOf(&json!(["first", ""]), false), "");

		assert_eq!(WebviewViewIDOf(&json!(["first", ""]), true), "first");

		assert_eq!(
			WebviewViewIDOf(&json!({ "args": ["handle", "view"] }), true),

			"view"
		);
	}

	#[test]
	fn PanelCreatePayload_Defaults_Title_To_View_Type() {
		let Payload = PanelCreatePayload(
			json!({ "identifier": "ext" }),

			json!("panel-1"),

			"custom.view".to_string(),

			&json!({ "panelOptions": { "enableFindWidget": true } }),

			&json!({ "preserveFocus": true, "viewColumn": 2 }),

			None,
		);

		assert_eq!(Payload["title"], json!("custom.view"));

		assert_eq!(Payload["handle"], json!("panel-1"));

		assert_eq!(Payload["preserveFocus"], json!(true));

		assert_eq!(Payload["viewColumn"], json!(2));

		assert_eq!(Payload["options"]["enableFindWidget"], json!(true));
	}

	#[test]
	fn NumberAt_And_FlagAt_Read_Named_And_Positional_Values() {
		let Named = json!({
			"preserveFocus": true,
			"stateID": 7,
			"symbol": 3,
			"version": 2,
		});

		assert_eq!(NumberAt(&Named, "version", 1), 2);

		assert_eq!(NumberAt(&Named, "symbol", 2), 3);

		assert_eq!(NumberAt(&Named, "stateID", 1), 7);

		assert!(FlagAt(&Named, "preserveFocus", 3));

		let Positional = json!(["handle", 5, 4, true]);

		assert_eq!(NumberAt(&Positional, "stateID", 1), 5);

		assert_eq!(NumberAt(&Positional, "symbol", 2), 4);

		assert!(FlagAt(&Positional, "preserveFocus", 3));

		assert_eq!(NumberAt(&json!({ "stateID": -1 }), "stateID", 1), 0);

		assert_eq!(
			NumberAt(&json!({ "stateID": 4294967296u64 }), "stateID", 1),

			u32::MAX
		);

		assert!(!FlagAt(
			&json!({ "preserveFocus": "yes" }),

			"preserveFocus",

			3
		));
	}

	use serde_json::json;

	use super::{
		super::{
			Params::WebviewViewIDOf::Fn as WebviewViewIDOf,
			Payload::{
				PanelCreatePayload::Fn as PanelCreatePayload,
				PanelOptionsOf::Fn as PanelOptionsOf,
			},
		},
		*,
	};
}

use std::sync::Arc;

use Common::{
	CustomEditor,
	CustomEditor::ContractCustomEditor as _,
	Environment::Requires::EnvironmentRequires as _,
	Webview,
	Webview::Provider::WebviewProviderTrait as _,
};

use serde_json::{Value, json};

use tauri::Runtime;

use url::Url;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::Text::{
			StrAt::Fn as StrAt,
			StringAt::Fn as StringAt,
		},
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
	dev_log,
};
