//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::CreateEffect: window effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   handles `Window.ShowMessage`, `Window.ShowQuickPick`,
//!   `Window.ShowInputBox`, `Window.ShowOpenDialog`, `Window.ShowSaveDialog`,
//!   `Window.GetInitialState` / `getInitialState`, `Window.OpenURI` /
//!   `openUri`, `Window.AsExternalURI`, `Window.RevealRange`,
//!   `Window.ShowTextDocument`, `setStatusBarMessage`, `createStatusBarItem`,
//!   `createOutputChannel`, the `output.*` service methods and the
//!   `MainThreadQuickOpenShape` methods; returns `None` otherwise.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses an emit failure by removing the pending request and returning
//!   `Err(String)` for dialogs or `null` for `Window.ShowMessage` (mechanism:
//!   `match` on the emit `Result`).
//! - The full per-method contract (state machines, payload shapes, scheme
//!   routing) is documented on the `WindowUI` router.
//!
//! ## Limits
//!
//! - Does not cover every `Window.*` method; an unlisted method fails in the
//!   dispatcher.
//! - The dialog methods do not time out the wait for the frontend reply.
//! - Does not report `Window.ShowMessage` emit failures to the caller.
//! - `Window.GetInitialState` reads the state recorded by
//!   `Binary/Main/AppLifecycle/Close.rs`; it does not query the Tauri window
//!   itself.
//! - `Window.OpenURI` waits up to 300 s for Sky's `EditorOpenDocument` reply on
//!   the editor route; external schemes bypass Sky and return the
//!   `OpenExternal` result directly.
//! - `Window.AsExternalURI` resolves loopback URIs through the shared
//!   tunnel/remote state only: it opens a tunnel on demand when the tunnel
//!   provider is active, otherwise it leaves a loopback URI unchanged (the same
//!   limit as `ResolveWithTunnel`). When the ext-host options carry
//!   `allowTunneling: false`, the parsed URI is returned unchanged without
//!   consulting or opening a tunnel. The pure `VSCodeAPI/env/asExternalUri`
//!   tile remains a non-tunnel echo compatibility path.

/// Builds the effect for a window method, or returns `None` when `MethodName`
/// is not matched.
///
/// The returned effect resolves to the frontend reply or an error string.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		// MainThreadWindowShape.$getInitialState: read the real main-window
		// focus/active state recorded from Tauri window events.
		"Window.GetInitialState" | "getInitialState" => {
			effect!(run_time, {
				let Stored = run_time
					.Environment
					.ApplicationState
					.Workspace
					.GetWindowState();

				Ok(json!({
					"isActive": Stored.IsActive,
					"isFocused": Stored.IsFocused,
				}))
			})
		},

		// MainThreadWindowShape.$openUri(uri, uriString, options): route
		// external schemes straight to the OS opener and editor schemes through
		// Sky's editor bridge. State machine: OpenRequested ->
		// Routed(External|Editor) -> Opened/Resolved.
		"Window.OpenUri" | "openUri" => {
			effect!(run_time, {
				let URI = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let URIString = Parameters
					.get(1)
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.map(str::to_string);

				let Text = URIString
					.clone()
					.or_else(|| super::OpenURI::OpenURIText::Fn(&URI))
					.unwrap_or_default();

				let Scheme = super::OpenURI::OpenURIScheme::Fn(&Text);

				if super::OpenURI::IsExternalOpenScheme::Fn(&Scheme) {
					// Routed(External): no pending UI request, so a missing or
					// slow Sky bridge cannot hang the extension's promise.
					match crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Dispatch::Fn::Fn(
						run_time.clone(),

						vec![Value::String(Text)],
					)
					.await
					{
						Ok(Value::Bool(Opened)) => Ok(json!(Opened)),

						Ok(_) => Ok(json!(true)),

						Err(Error) => {
							dev_log!(
								"ipc",

								"warn: [Window.OpenUri] external open failed \
								 ({:?})",
								Error
							);

							Ok(json!(false))
						},
					}
				} else if Text.is_empty() {
					// No URI to open: resolve immediately instead of emitting
					// an unresolvable UI request.
					Ok(json!(false))
				} else {
					// Routed(Editor): file, untitled and other schemes. Send
					// the URI string; Sky lifts `scheme:path` strings (e.g.
					// `untitled:Untitled-1`) into URI components before
					// opening.
					let Payload = json!({
						"uri": Text,
						"viewColumn": Value::Null,
					});

					match crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
						&run_time.Environment,

						"sky://editor/openDocument",

						Payload,
					)
					.await
					{
						Ok(Value) => Ok(Value),

						Err(Error) => {
							dev_log!(
								"ipc",

								"warn: [Window.OpenUri] Sky did not answer \
								 ({:?})",
								Error
							);

							Ok(json!(false))
						},
					}
				}
			})
		},

		// MainThreadWindowShape.$asExternalUri(uri, options): resolve the URI
		// through the shared tunnel/remote resolver and return the same
		// URIComponents shape as the generic-request provider and the
		// env:asExternalUri IPC handler.
		"Window.AsExternalUri" => {
			effect!(run_time, {
				let AllowTunneling =
					crate::RPC::CocoonService::Protocol::GenericRequest::Providers::AsExternalURI::AllowTunneling::Fn(
						&Parameters,
					);

				let Raw = match &Parameters {
					Value::Array(Items) => {
						Items.first().cloned().unwrap_or(Value::Null)
					},

					Value::Object(Map) => {
						Map.get("uri")
							.cloned()
							.unwrap_or_else(|| Parameters.clone())
					},

					_ => Parameters.clone(),
				};

				let Text =
					super::OpenURI::OpenURIText::Fn(&Raw).unwrap_or_default();

				if Text.is_empty() {
					return Ok(Raw);
				}

				let Parsed = Text
					.parse::<url::Url>()
					.or_else(|_| url::Url::parse("file:///"));

				match Parsed {
					Ok(URI) => {
						if !AllowTunneling {
							return Ok(
								crate::RPC::CocoonService::Protocol::GenericRequest::Providers::AsExternalURI::Resolution::Components::Fn(
									&URI,
								),
							);
						}

						match crate::RPC::CocoonService::Protocol::GenericRequest::Providers::AsExternalURI::Resolution::ResolveWithTunnel::Fn(
							&URI,

							&run_time.Environment,
						)
						.await
						{
							Ok(Resolved) => Ok(
								crate::RPC::CocoonService::Protocol::GenericRequest::Providers::AsExternalURI::Resolution::Components::Fn(
									&Resolved,
								),
							),

							Err(Reason) => {
								Err(format!("asExternalUri: {}", Reason))
							},
						}
					},

					Err(Why) => {
						Err(format!(
							"asExternalUri: invalid URI '{}' ({})",
							Text, Why
						))
					},
				}
			})
		},

		// Canonical Window spelling for the editor reveal request.
		"Window.RevealRange" => {
			effect!(run_time, {
				// swallow-policy: justified: fire-and-forget renderer emit;
				// transport closed is an expected failure
				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://editor/revealRange",
					Parameters.clone(),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:WindowUI",
					),
				)
			})
		},

		// Canonical Window spelling for showing a document.
		"Window.ShowTextDocument" => {
			effect!(run_time, {
				let Payload =
					super::ShowTextDocument::ShowTextDocumentPayload::Fn(
						&Parameters,
					);

				match crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
					&run_time.Environment,

					"sky://window/showTextDocument",

					Payload,
				)
				.await
				{
					Ok(Value) => Ok(Value),
					Err(Error) => {
						dev_log!(
							"ipc",

							"warn: [Window.ShowTextDocument] Sky did not \
							 answer ({:?})",
							Error
						);

						Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Effect:WindowUI"))
					},
				}
			})
		},

		// Extension API `window.setStatusBarMessage(text, timeout?)`.
		"setStatusBarMessage" => {
			effect!(run_time, {
				let provider: Arc<
					dyn Common::StatusBar::Provider::StatusBarProviderTrait,
				> = run_time.Environment.Require();

				let Text = StringAt(&Parameters, 0);

				let Timeout =
					Parameters.get(1).and_then(Value::as_u64).unwrap_or(0);

				let ID = crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::NewID::Fn::Fn(
					"window-status",
				);

				M!(provider
					.SetStatusBarMessage(ID.clone(), Text)
					.await
					.map(|_| json!(null))
					|> Text)?;

				if Timeout > 0 {
					let provider = provider.clone();

					let ID = ID.clone();

					Hosted::Execution::Spawn::Owned(
						Hosted::Execution::Lane::ExecutionLane::Background,
						async move {
							tokio::time::sleep(
								std::time::Duration::from_millis(Timeout),
							)
							.await;

							let _ = provider.DisposeStatusBarMessage(ID).await;
						},
					)
					.expect("Hosted::Execution spawn requires a Tokio runtime");
				}

				Ok(json!(ID))
			})
		},

		// Extension API `window.createStatusBarItem(alignment?, priority?)`.
		"createStatusBarItem" => {
			effect!(run_time, {
				let provider: Arc<
					dyn Common::StatusBar::Provider::StatusBarProviderTrait,
				> = run_time.Environment.Require();

				let Alignment =
					Parameters.get(0).and_then(Value::as_u64).unwrap_or(1);

				let Priority = Parameters.get(1).and_then(Value::as_f64);

				let ID = crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::NewID::Fn::Fn(
					"statusbar-item",
				);

				let Entry = StatusBarStruct {
					EntryIdentifier: ID.clone(),
					ItemIdentifier: ID.clone(),
					ExtensionIdentifier: "window".to_string(),
					Name: None,
					Text: String::new(),
					Tooltip: None,
					HasTooltipProvider: false,
					Command: None,
					Color: None,
					BackgroundColor: None,
					IsAlignedLeft: Alignment != 2,
					Priority,
					AccessibilityInformation: None,
				};

				M!(provider
					.SetStatusBarEntry(Entry)
					.await
					.map(|_| json!(null))
					|> Text)?;

				Ok(json!(ID))
			})
		},

		// Extension API `window.createOutputChannel(name)`.
		"createOutputChannel" => {
			effect!(run_time, {
				let Name = match &Parameters {
					Value::Array(Items) => {
						Items
							.first()
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					Value::Object(Object) => {
						Object
							.get("name")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				let ID = crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::NewID::Fn::Fn(
					"output",
				);

				#[cfg(not(feature = "ReactorOutput"))]
				crate::RPC::CocoonService::Protocol::GenericNotification::SkyEmit::Output::OutputCreate::Fn(
					json!(OutputCreateDTO { id: ID.clone(), name: Name }),

					&run_time.Environment,
				);

				#[cfg(feature = "ReactorOutput")]
				crate::RPC::CocoonService::Protocol::GenericNotification::SkyEmit::Output::OutputCreate::Fn(
					json!(OutputCreateDTO { id: ID.clone(), name: Name }),

					&run_time.Environment,
				)
				.await;

				Ok(json!(ID))
			})
		},

		"Window.ShowMessage" => {
			effect!(run_time, {
				let Parameters = Parameters.clone();

				use std::sync::atomic::{AtomicU64, Ordering as AO};

				use tauri::Emitter;

				let AppHandle = run_time.Environment.ApplicationHandle.clone();

				let Payload = ArrayUnwrap(&Parameters);

				let Message =
					M!(Payload |> Key("message") |> Texted |> Or("") |> Genic);

				// `severity` is the canonical spelling on every other
				// notification path; `level` is the legacy `Window.ShowMessage`
				// field. Accept both so a `severity`-only caller does not fall
				// back to `"info"`.
				let Level = Payload
					.get("severity")
					.or_else(|| Payload.get("level"))
					.and_then(Value::as_str)
					.unwrap_or("info")
					.to_string();

				let Items = M!(Payload
					|> Key("items")
					|> Listed
					|> Map(|A| A.clone())
					|> Default);

				let Options = M!(Payload
					|> Key("options")
					|> Clone
					|> Or(json!({})));

				if Items.is_empty() {
					// Fire-and-forget: no action buttons needed.
					// swallow-policy: justified: fire-and-forget renderer emit;
					// transport closed is an expected failure
					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&AppHandle,
						"sky://notification/show",
						json!({
							"message": Message,
							"severity": Level,
							"actions": [],
							"options": Options,
						}),
					);

					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:WindowUI",
						),
					);
				}

				// Round-trip: emit to the show-message-request channel
				// (which INotificationService handles with real action
				// buttons) and block until the user clicks or dismisses.
				static UIMessageSequence: AtomicU64 = AtomicU64::new(1);

				let Nonce = format!(
					"msg-{}",
					UIMessageSequence.fetch_add(1, AO::Relaxed)
				);

				let (tx, rx) = tokio::sync::oneshot::channel();

				#[cfg(not(feature = "ReactorUIState"))]
				run_time
					.Environment
					.ApplicationState
					.UI
					.AddPendingRequest(Nonce.clone(), tx);

				#[cfg(feature = "ReactorUIState")]
				run_time
					.Environment
					.ApplicationState
					.UI
					.AddPendingRequest(Nonce.clone(), tx)
					.await;

				let Actions: Vec<serde_json::Value> = Items
					.iter()
					.map(|Item| {
						if Item.is_string() {
							json!({ "title": Item })
						} else {
							Item.clone()
						}
					})
					.collect();

				match AppHandle.emit(
					"sky://ui/show-message-request",
					json!({
						"Origin": Common::IPC::Origin::Origin::Mountain.AsStr(),
						"RequestIdentifier": Nonce,
						"Payload": {
							"Severity": Level,
							"Message": Message,
							"Options": { "Actions": Actions },
							"MessageOptions": Options,
						},
					}),
				) {
					Err(Error) => {
						#[cfg(not(feature = "ReactorUIState"))]
						run_time
							.Environment
							.ApplicationState
							.UI
							.RemovePendingRequest(&Nonce);

						#[cfg(feature = "ReactorUIState")]
						run_time
							.Environment
							.ApplicationState
							.UI
							.RemovePendingRequest(&Nonce)
							.await;

						dev_log!(
							"notification",
							"warn: [Window.ShowMessage] emit failed: {}",
							Error
						);

						return Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:WindowUI",
							),
						);
					},

					Ok(_) => {},
				}

				match rx.await {
					Ok(Ok(Value)) => {
						let Handle = Value.as_str().and_then(|Title| {
							crate::RPC::CocoonService::Protocol::GenericRequest::WindowDialogs::Dialog::ShowMessage::ActionHandle::Fn(
								&Items, Title,
							)
						});

						match Handle {
							Some(Handle) => Ok(json!(Handle)),

							None => Store::Foundation::Discard::Ack::Fn(
								Store::Foundation::Discard::Reason::DiscardReasonRow::New(
									"Effect:WindowUI",
								),
							),
						}
					},

					_ => {
						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:WindowUI",
							),
						)
					},
				}
			})
		},

		"Window.ShowQuickPick"
		| "Window.ShowInputBox"
		| "Window.ShowOpenDialog"
		| "Window.ShowSaveDialog" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				use tauri::Emitter;

				let Args = EnsureArray(&Parameters);

				let Channel = match MethodNameOwned.as_str() {
					"Window.ShowQuickPick" => "sky://quickpick/show",
					"Window.ShowInputBox" => "sky://input-box/show",
					"Window.ShowOpenDialog" => "sky://dialog/open",
					"Window.ShowSaveDialog" => "sky://dialog/save",
					_ => "sky://quickpick/show",
				};

				use std::sync::atomic::{AtomicU64, Ordering as AO};

				static UISequence: AtomicU64 = AtomicU64::new(1);

				let Nonce =
					format!("ui-{}", UISequence.fetch_add(1, AO::Relaxed));

				// Register the reply channel before emitting so the
				// frontend can never race-resolve before we are waiting.
				let (tx, rx) = tokio::sync::oneshot::channel();

				#[cfg(not(feature = "ReactorUIState"))]
				run_time
					.Environment
					.ApplicationState
					.UI
					.AddPendingRequest(Nonce.clone(), tx);

				#[cfg(feature = "ReactorUIState")]
				run_time
					.Environment
					.ApplicationState
					.UI
					.AddPendingRequest(Nonce.clone(), tx)
					.await;

				let AppHandle = run_time.Environment.ApplicationHandle.clone();

				match AppHandle
					.emit(Channel, json!({ "nonce": Nonce, "args": Args }))
				{
					Err(Error) => {
						// Emit failed -- remove the dangling sender so the map
						// does not grow unboundedly on repeated failures.
						#[cfg(not(feature = "ReactorUIState"))]
						run_time
							.Environment
							.ApplicationState
							.UI
							.RemovePendingRequest(&Nonce.clone());

						#[cfg(feature = "ReactorUIState")]
						run_time
							.Environment
							.ApplicationState
							.UI
							.RemovePendingRequest(&Nonce.clone())
							.await;

						dev_log!(
							"ipc",
							"warn: [{}] {} emit failed: {}",
							MethodNameOwned,
							Channel,
							Error
						);

						return Err(format!(
							"[{}] emit failed: {}",
							MethodNameOwned, Error
						));
					},

					Ok(_) => {},
				}

				// Block until the frontend calls ResolveUIRequest with
				// the same nonce, or the sender is dropped (dialog
				// dismissed / window closed).
				match rx.await {
					Ok(Ok(Value)) => Ok(Value),
					Ok(Err(Failure)) => Err(Failure.to_string()),
					Err(_RecvError) => {
						// Sender was dropped without a reply -- the user
						// dismissed the dialog.  Return null so the extension
						// host sees `undefined` (VS Code contract for cancelled
						// quick-pick / input-box).
						dev_log!(
							"ipc",
							"[{}] dialog dismissed (nonce dropped)",
							MethodNameOwned
						);

						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:WindowUI",
							),
						)
					},
				}
			})
		},

		// ---- MainThreadOutputServiceShape ----
		// `$register(label, file, languageId, extensionId)` creates an output
		// channel whose content the extension host writes to `file`; the id
		// returned is the label, which the subsequent `$update`/`$reveal`/
		// `$close`/`$dispose` calls pass back.
		"output.create" => {
			effect!(run_time, {
				let Label =
					super::Output::FieldOrAt::Fn(&Parameters, "label", 0);

				let File = match &Parameters {
					Value::Array(_) => {
						Parameters.get(1).cloned().unwrap_or(Value::Null)
					},

					Value::Object(Object) => {
						Object.get("file").cloned().unwrap_or(Value::Null)
					},

					_ => Value::Null,
				};

				let ID = match Label.is_empty() {
					true => {
						crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::NewID::Fn::Fn(
							"output",
						)
					},

					false => Label.clone(),
				};

				if let Some(FileText) = super::Output::FileURIText::Fn(&File) {
					if let Ok(mut Map) =
						super::Output::OutputChannelFiles::Static.lock()
					{
						Map.insert(ID.clone(), FileText);
					}
				}

				#[cfg(not(feature = "ReactorOutput"))]
				crate::RPC::CocoonService::Protocol::GenericNotification::SkyEmit::Output::OutputCreate::Fn(
					json!(OutputCreateDTO { id: ID.clone(), name: Label }),

					&run_time.Environment,
				);

				#[cfg(feature = "ReactorOutput")]
				crate::RPC::CocoonService::Protocol::GenericNotification::SkyEmit::Output::OutputCreate::Fn(
					json!(OutputCreateDTO { id: ID.clone(), name: Label }),

					&run_time.Environment,
				)
				.await;

				Ok(json!(ID))
			})
		},

		// `$update(channelId, mode, till)`: mode 1 appends to the backing
		// file, 2 replaces, 3 clears. Re-read the file and hand the renderer
		// one complete snapshot; clear maps to the clear channel.
		"output.replace" => {
			effect!(run_time, {
				let Channel = super::Output::OutputChannelOf::Fn(&Parameters);

				let Mode = match &Parameters {
					Value::Array(_) => {
						Parameters.get(1).and_then(Value::as_u64).unwrap_or(1)
					},

					Value::Object(Object) => {
						Object.get("mode").and_then(Value::as_u64).unwrap_or(1)
					},

					_ => 1,
				};

				let File = super::Output::OutputChannelFiles::Static
					.lock()
					.ok()
					.and_then(|Map| Map.get(&Channel).cloned());

				let mut Replaced = false;

				if let Some(File) = File {
					let Path =
						crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
							&File,
						);

					if let Ok(Content) = tokio::fs::read_to_string(&Path).await
					{
						if Mode != 3 {
							if let Err(Error) =
								run_time.Environment.ApplicationHandle.emit_to(
									"main",
									"sky://output/replace",
									OutputReplaceDTO {
										channel: Channel.clone(),
										value: Content,
									},
								) {
								crate::dev_log!(
									"ipc",
									"warn: [SkyEmit] targeted renderer emit failed: {:?}",
									Error
								);
							}

							Replaced = true;
						}
					}
				}

				if Mode == 3 || !Replaced {
					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://output/clear",
							OutputClearDTO { channel: Channel },
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:WindowUI",
					),
				)
			})
		},

		// `$reveal(channelId, preserveFocus)`.
		"output.show" => {
			effect!(run_time, {
				let Channel = super::Output::OutputChannelOf::Fn(&Parameters);

				let PreserveFocus = match &Parameters {
					Value::Array(_) => {
						Parameters
							.get(1)
							.and_then(Value::as_bool)
							.unwrap_or(false)
					},

					Value::Object(Object) => {
						Object
							.get("preserveFocus")
							.and_then(Value::as_bool)
							.unwrap_or(false)
					},

					_ => false,
				};

				if let Err(Error) =
					run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://output/show",
						OutputShowDTO {
							channel: Channel,
							preserve_focus: Some(PreserveFocus),
							visible: None,
						},
					) {
					crate::dev_log!(
						"ipc",
						"warn: [SkyEmit] targeted renderer emit failed: {:?}",
						Error
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:WindowUI",
					),
				)
			})
		},

		// `$close(channelId)` / `$dispose(channelId)`.
		"output.dispose" => {
			effect!(run_time, {
				let Channel = super::Output::OutputChannelOf::Fn(&Parameters);

				if let Ok(mut Map) =
					super::Output::OutputChannelFiles::Static.lock()
				{
					Map.remove(&Channel);
				}

				#[cfg(not(feature = "ReactorOutput"))]
				crate::RPC::CocoonService::Protocol::GenericNotification::SkyEmit::Output::OutputDispose::Fn(
					json!(OutputDisposeDTO { channel: Channel }),

					&run_time.Environment,
				);

				#[cfg(feature = "ReactorOutput")]
				crate::RPC::CocoonService::Protocol::GenericNotification::SkyEmit::Output::OutputDispose::Fn(
					json!(OutputDisposeDTO { channel: Channel }),

					&run_time.Environment,
				)
				.await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:WindowUI",
					),
				)
			})
		},

		// ---- MainThreadQuickOpenShape ----
		// `$createOrUpdate(params)` stores the transfer state for the
		// instance; `$setItems`/`$setError` update it; `$show` sends the
		// accumulated state to Sky's quick-pick UI and maps the selected
		// item(s) back to indices.
		"createOrUpdate" => {
			effect!(run_time, {
				let _ = run_time;

				let Params = match &Parameters {
					Value::Array(_) => {
						Parameters.get(0).cloned().unwrap_or(Value::Null)
					},

					_ => Parameters.clone(),
				};

				if let Some(ID) = Params.get("id").and_then(Value::as_u64) {
					if let (Ok(mut Guard), Some(Source)) = (
						super::QuickOpen::QuickOpenInstances::Static.lock(),
						Params.as_object(),
					) {
						let Entry =
							Guard.entry(ID).or_insert_with(|| json!({}));

						if let Some(Target) = Entry.as_object_mut() {
							for (Key, Value_) in Source {
								Target.insert(Key.clone(), Value_.clone());
							}
						}
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:WindowUI",
					),
				)
			})
		},

		"setItems" | "setError" => {
			let Field = match MethodName {
				"setItems" => "items",

				_ => "error",
			};

			effect!(run_time, {
				let _ = run_time;

				let ID = Parameters.get(0).and_then(Value::as_u64);

				let Payload = Parameters.get(1).cloned().unwrap_or(Value::Null);

				if let (Some(ID), Ok(mut Guard)) =
					(ID, super::QuickOpen::QuickOpenInstances::Static.lock())
				{
					let Entry = Guard.entry(ID).or_insert_with(|| json!({}));

					if let Some(Target) = Entry.as_object_mut() {
						Target.insert(Field.to_string(), Payload);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:WindowUI",
					),
				)
			})
		},

		"MainThreadQuickOpenShape.dispose" | "dispose" => {
			effect!(run_time, {
				let _ = run_time;

				if let Some(ID) = Parameters.get(0).and_then(Value::as_u64) {
					if let Ok(mut Guard) =
						super::QuickOpen::QuickOpenInstances::Static.lock()
					{
						Guard.remove(&ID);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:WindowUI",
					),
				)
			})
		},

		"MainThreadQuickOpenShape.show" | "show" => {
			effect!(run_time, {
				let ID = Parameters.get(0).and_then(Value::as_u64).unwrap_or(0);

				let State = super::QuickOpen::QuickOpenInstances::Static
					.lock()
					.ok()
					.and_then(|Guard| Guard.get(&ID).cloned())
					.unwrap_or(Value::Null);

				let Items =
					State.get("items").cloned().unwrap_or_else(|| json!([]));

				let Options = match Parameters.get(1) {
					Some(Value::Object(_)) => {
						Parameters.get(1).cloned().unwrap_or_else(|| json!({}))
					},

					_ => {
						State
							.get("options")
							.cloned()
							.unwrap_or_else(|| json!({}))
					},
				};

				let Selected =
					crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
						&run_time.Environment,

						"sky://quickpick/show",

						json!({ "Items": Items, "Options": Options }),
					)
					.await
					.unwrap_or(Value::Null);

				let List = Items.as_array().cloned().unwrap_or_default();

				match &Selected {
					Value::Object(_) => {
						match super::QuickOpen::QuickPickIndex::Fn(
							&List, &Selected,
						) {
							Some(Index) => Ok(json!(Index)),

							None => Store::Foundation::Discard::Ack::Fn(
								Store::Foundation::Discard::Reason::DiscardReasonRow::New(
									"Effect:WindowUI",
								),
							),
						}
					},

					Value::Array(Selections) => {
						let Indices:Vec<Value> = Selections
							.iter()
							.filter_map(|Entry| {
								super::QuickOpen::QuickPickIndex::Fn(
									&List, Entry,
								)
								.map(|Index| json!(Index))
							})
							.collect();

						Ok(json!(Indices))
					},

					Value::Number(Number) => Ok(json!(Number)),

					_ => {
						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:WindowUI",
							),
						)
					},
				}
			})
		},

		// `$input(options, validateInput, token)`: one-shot input box; the
		// reply is the entered text or `undefined`.
		"input" => {
			effect!(run_time, {
				let Options = match &Parameters {
					Value::Array(_) => {
						Parameters.get(0).cloned().unwrap_or_else(|| json!({}))
					},

					_ => Parameters.clone(),
				};

				let Result =
					crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
						&run_time.Environment,

						"sky://input-box/show",

						Options,
					)
					.await
					.unwrap_or(Value::Null);

				Ok(Result)
			})
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Generated::Contract::CrossLanguage::{
		OutputClearDTO,
		OutputCreateDTO,
		OutputDisposeDTO,
		OutputReplaceDTO,
		OutputShowDTO,
	},
	StatusBar::{
		DTO::StatusBarDTORow as StatusBarStruct,
		Provider::StatusBarProviderTrait as _,
	},
};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			Shape::{
				ArrayUnwrap::Fn as ArrayUnwrap,
				EnsureArray::Fn as EnsureArray,
			},
			Text::StringAt::Fn as StringAt,
		},
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
	dev_log,
};
