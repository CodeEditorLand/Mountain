//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI: window methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for the `Window.` prefix, the window
//!   helpers `setStatusBarMessage`, `createStatusBarItem` and
//!   `createOutputChannel`, the bare MainThread `getInitialState`/`openUri`
//!   aliases, the `output.create`/`output.replace`/`output.show`/
//!   `output.dispose` output-service methods and the `MainThreadQuickOpenShape`
//!   methods (`createOrUpdate`, `input`, `setError`, `setItems`,
//!   `MainThreadQuickOpenShape.show`/`.dispose`).
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `Window.ShowMessage`, `Window.ShowQuickPick`,
//!   `Window.ShowInputBox`, `Window.ShowOpenDialog` and
//!   `Window.ShowSaveDialog`; returns `None` otherwise.
//! - `Window.ShowMessage` with no items emits `sky://notification/show` and
//!   returns `null`; with items it registers a pending request, emits
//!   `sky://ui/show-message-request` and awaits the reply, returning its value
//!   or `null`.
//! - The dialog methods register a pending request, emit the matching `sky://`
//!   channel with `{ nonce, args }` and await the reply; a dropped sender
//!   resolves to `null`.
//! - `output.create` registers the channel through the Sky output emit and
//!   returns the channel id; `output.replace` re-reads the extension host's
//!   backing file and emits `sky://output/replace` (or `clear` for mode 3);
//!   `output.show` and `output.dispose` emit the show/dispose channels.
//! - `MainThreadQuickOpenShape` keeps per-instance state; `$show` sends the
//!   quick-pick request and maps the selected item(s) back to indices, and
//!   `$input` sends the input-box request.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses an emit failure by removing the pending request and returning
//!   `Err(String)` for dialogs or `null` for `Window.ShowMessage` (mechanism:
//!   `match` on the emit `Result`).
//!
//! ## Limits
//!
//! - Does not cover every `Window.*` method; an unlisted method fails in the
//!   dispatcher.
//! - Does not time out the wait for the frontend reply.
//! - Does not report `Window.ShowMessage` emit failures to the caller.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is a window method.
pub fn Matches(MethodName:&str) -> bool {
	// Matches every Window.* method; only the arms in CreateEffect handle it.
	crate::EffectClaims::Matches("WindowUI", MethodName)
}

use std::{
	collections::HashMap,
	sync::{Arc, Mutex},
};

use Common::{
	Environment::Requires::Trait as _,
	StatusBar::{DTO::Struct as StatusBarStruct, Provider::Trait as _},
};
use once_cell::sync::Lazy;
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			ArrayUnwrap,
			EnsureArray,
			StringAt,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// File URI backing one MainThreadOutputServiceShape channel, keyed by the
/// channel id returned from `output.create`.
static OutputChannelFiles:Lazy<Mutex<HashMap<String, String>>> =
	Lazy::new(|| Mutex::new(HashMap::new()));

/// Per-instance QuickOpen state keyed by the instance id Cocoon allocates.
static QuickOpenInstances:Lazy<Mutex<HashMap<u64, Value>>> =
	Lazy::new(|| Mutex::new(HashMap::new()));

/// Reads a string field from either a named object or the positional index.
fn FieldOrAt(Parameters:&Value, Name:&str, Index:usize) -> String {
	match Parameters {
		Value::Array(_) => {
			Parameters
				.get(Index)
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		Value::Object(Object) => {
			Object.get(Name).and_then(Value::as_str).unwrap_or("").to_string()
		},

		_ => String::new(),
	}
}

/// Reads a URI-shaped value into its string form.
fn FileUriText(Value:&Value) -> Option<String> {
	match Value {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Finds the index of a selected quick-pick item in `Items` by label.
fn QuickPickIndex(Items:&[Value], Selected:&Value) -> Option<usize> {
	let Label = Selected.get("label").and_then(Value::as_str);

	Items.iter().position(|Item| {
		let ItemLabel =
			Item.get("label").and_then(Value::as_str).or_else(|| Item.as_str());

		match (ItemLabel, Label) {
			(Some(A), Some(B)) => A == B,

			_ => Item == Selected,
		}
	})
}

/// Builds the effect for a window method, or returns `None` when `MethodName`
/// is not matched.
///
/// The returned effect resolves to the frontend reply or an error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		// MainThreadWindowShape.$getInitialState. Cocoon answers this
		// natively today; the effect keeps the same shape for other callers.
		"Window.GetInitialState" | "getInitialState" => {
			effect!(_run_time, {
				Ok(json!({ "isActive": true, "isFocused": true }))
			})
		},

		// MainThreadWindowShape.$openUri(uri, uriString, options): open the
		// document through Sky's editor bridge.
		"Window.OpenUri" | "openUri" => {
			effect!(run_time, {
				let URI = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let URIString = Parameters
					.get(1)
					.and_then(Value::as_str)
					.map(str::to_string);

				let Payload = json!({
					"uri": URIString.unwrap_or_else(|| URI.to_string()),
					"viewColumn": Value::Null,
				});

				match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					"sky://editor/openDocument",

					Payload,
				)
				.await
				{
					Ok(_) => Ok(json!(true)),
					Err(Error) => {
						dev_log!(
							"ipc",

							"warn: [Window.OpenUri] Sky did not answer ({:?})",

							Error
						);

						Ok(json!(false))
					},
				}
			})
		},

		// MainThreadWindowShape.$asExternalUri(uri, options): the URI is
		// already resolvable locally, so echo it back.
		"Window.AsExternalUri" => {
			effect!(_run_time, {
				Ok(Parameters.get(0).cloned().unwrap_or(Value::Null))
			})
		},

		// Canonical Window spelling for the editor reveal request.
		"Window.RevealRange" => {
			effect!(run_time, {
				let _ = run_time
					.Environment
					.ApplicationHandle
					.emit("sky://editor/revealRange", Parameters.clone());

				Ok(json!(null))
			})
		},

		// Canonical Window spelling for showing a document.
		"Window.ShowTextDocument" => {
			effect!(run_time, {
				match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					"sky://window/showTextDocument",

					Parameters.clone(),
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

						Ok(json!(null))
					},
				}
			})
		},

		// Extension API `window.setStatusBarMessage(text, timeout?)`.
		"setStatusBarMessage" => {
			effect!(run_time, {
				let provider:Arc<dyn Common::StatusBar::Provider::Trait> =
					run_time.Environment.Require();

				let Text = StringAt(&Parameters, 0);

				let Timeout =
					Parameters.get(1).and_then(Value::as_u64).unwrap_or(0);

				let Stamp = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|D| D.as_millis())
					.unwrap_or(0);

				let ID = format!("window-status-{}", Stamp);

				M!(provider
					.SetStatusBarMessage(ID.clone(), Text)
					.await
					.map(|_| json!(null))
					|> Text)?;

				if Timeout > 0 {
					let provider = provider.clone();

					let ID = ID.clone();

					tokio::spawn(async move {
						tokio::time::sleep(std::time::Duration::from_millis(
							Timeout,
						))
						.await;

						let _ = provider.DisposeStatusBarMessage(ID).await;
					});
				}

				Ok(json!(ID))
			})
		},

		// Extension API `window.createStatusBarItem(alignment?, priority?)`.
		"createStatusBarItem" => {
			effect!(run_time, {
				let provider:Arc<dyn Common::StatusBar::Provider::Trait> =
					run_time.Environment.Require();

				let Alignment =
					Parameters.get(0).and_then(Value::as_u64).unwrap_or(1);

				let Priority = Parameters.get(1).and_then(Value::as_f64);

				let Stamp = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|D| D.as_millis())
					.unwrap_or(0);

				let ID = format!("statusbar-item-{}", Stamp);

				let Entry = StatusBarStruct {
					EntryIdentifier:ID.clone(),
					ItemIdentifier:ID.clone(),
					ExtensionIdentifier:"window".to_string(),
					Name:None,
					Text:String::new(),
					Tooltip:None,
					HasTooltipProvider:false,
					Command:None,
					Color:None,
					BackgroundColor:None,
					IsAlignedLeft:Alignment != 2,
					Priority,
					AccessibilityInformation:None,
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

				let Stamp = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|D| D.as_millis())
					.unwrap_or(0);

				let ID = format!("output-{}", Stamp);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://output/create",
					json!({ "id": ID, "name": Name }),
				);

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

				let Level = M!(Payload |> Key("level") |> Texted |> Or("info") |> Genic);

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
					let _ = AppHandle.emit(
						"sky://notification/show",
						json!({
							"message": Message,
							"severity": Level,
							"actions": [],
							"options": Options,
						}),
					);

					return Store::Discard::Ack(Store::Discard::Reason::New(
						"Effect:WindowUI",
					));
				}

				// Round-trip: emit to the show-message-request channel
				// (which INotificationService handles with real action
				// buttons) and block until the user clicks or dismisses.
				static UIMessageSequence:AtomicU64 = AtomicU64::new(1);

				let Nonce = format!(
					"msg-{}",
					UIMessageSequence.fetch_add(1, AO::Relaxed)
				);

				let (tx, rx) = tokio::sync::oneshot::channel();

				run_time
					.Environment
					.ApplicationState
					.UI
					.AddPendingRequest(Nonce.clone(), tx);

				let Actions:Vec<serde_json::Value> = Items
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
						"RequestIdentifier": Nonce,
						"Payload": {
							"Severity": Level,
							"Message": Message,
							"Options": { "Actions": Actions },
						},
					}),
				) {
					Err(Error) => {
						run_time
							.Environment
							.ApplicationState
							.UI
							.RemovePendingRequest(&Nonce);

						dev_log!(
							"notification",
							"warn: [Window.ShowMessage] emit failed: {}",
							Error
						);

						return Store::Discard::Ack(
							Store::Discard::Reason::New("Effect:WindowUI"),
						);
					},

					Ok(_) => {},
				}

				match rx.await {
					Ok(Ok(Value)) => Ok(Value),
					_ => {
						Store::Discard::Ack(Store::Discard::Reason::New(
							"Effect:WindowUI",
						))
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

				static UISequence:AtomicU64 = AtomicU64::new(1);

				let Nonce =
					format!("ui-{}", UISequence.fetch_add(1, AO::Relaxed));

				// Register the reply channel before emitting so the
				// frontend can never race-resolve before we are waiting.
				let (tx, rx) = tokio::sync::oneshot::channel();

				run_time
					.Environment
					.ApplicationState
					.UI
					.AddPendingRequest(Nonce.clone(), tx);

				let AppHandle = run_time.Environment.ApplicationHandle.clone();

				match AppHandle
					.emit(Channel, json!({ "nonce": Nonce, "args": Args }))
				{
					Err(Error) => {
						// Emit failed -- remove the dangling sender so the map
						// does not grow unboundedly on repeated failures.
						run_time
							.Environment
							.ApplicationState
							.UI
							.RemovePendingRequest(&Nonce.clone());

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

						Store::Discard::Ack(Store::Discard::Reason::New(
							"Effect:WindowUI",
						))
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
				let Label = FieldOrAt(&Parameters, "label", 0);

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
						let Stamp = std::time::SystemTime::now()
							.duration_since(std::time::UNIX_EPOCH)
							.map(|D| D.as_millis())
							.unwrap_or(0);

						format!("output-{}", Stamp)
					},

					false => Label.clone(),
				};

				if let Some(FileText) = FileUriText(&File) {
					if let Ok(mut Map) = OutputChannelFiles.lock() {
						Map.insert(ID.clone(), FileText);
					}
				}

				crate::RPC::CocoonService::GenericNotification::SkyEmit::OutputCreate::Fn(
					json!({ "id": ID, "name": Label }),

					&run_time.Environment,
				);

				Ok(json!(ID))
			})
		},

		// `$update(channelId, mode, till)`: mode 1 appends to the backing
		// file, 2 replaces, 3 clears. Re-read the file and hand the renderer
		// one complete snapshot; clear maps to the clear channel.
		"output.replace" => {
			effect!(run_time, {
				let Channel = match &Parameters {
					Value::Array(_) => {
						Parameters
							.get(0)
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					Value::Object(Object) => {
						Object
							.get("channelId")
							.or_else(|| Object.get("channel"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				let Mode = match &Parameters {
					Value::Array(_) => {
						Parameters.get(1).and_then(Value::as_u64).unwrap_or(1)
					},

					Value::Object(Object) => {
						Object.get("mode").and_then(Value::as_u64).unwrap_or(1)
					},

					_ => 1,
				};

				let File = OutputChannelFiles
					.lock()
					.ok()
					.and_then(|Map| Map.get(&Channel).cloned());

				let mut Replaced = false;

				if let Some(File) = File {
					let Path =
						crate::IPC::URIComponents::FromFilePath::ToPath(&File);

					if let Ok(Content) = tokio::fs::read_to_string(&Path).await
					{
						if Mode != 3 {
							let _ =
								run_time.Environment.ApplicationHandle.emit_to(
									"main",
									"sky://output/replace",
									json!({
										"channel": Channel,
										"value": Content,
									}),
								);

							Replaced = true;
						}
					}
				}

				if Mode == 3 || !Replaced {
					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://output/clear",
						json!({ "channel": Channel }),
					);
				}

				Ok(json!(null))
			})
		},

		// `$reveal(channelId, preserveFocus)`.
		"output.show" => {
			effect!(run_time, {
				let Channel = match &Parameters {
					Value::Array(_) => {
						Parameters
							.get(0)
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					Value::Object(Object) => {
						Object
							.get("channelId")
							.or_else(|| Object.get("channel"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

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

				let _ = run_time.Environment.ApplicationHandle.emit_to(
					"main",
					"sky://output/show",
					json!({
						"channel": Channel,
						"preserveFocus": PreserveFocus,
					}),
				);

				Ok(json!(null))
			})
		},

		// `$close(channelId)` / `$dispose(channelId)`.
		"output.dispose" => {
			effect!(run_time, {
				let Channel = match &Parameters {
					Value::Array(_) => {
						Parameters
							.get(0)
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					Value::Object(Object) => {
						Object
							.get("channelId")
							.or_else(|| Object.get("channel"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				if let Ok(mut Map) = OutputChannelFiles.lock() {
					Map.remove(&Channel);
				}

				crate::RPC::CocoonService::GenericNotification::SkyEmit::OutputDispose::Fn(
					json!({ "channel": Channel }),

					&run_time.Environment,
				);

				Ok(json!(null))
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

				if let Some(Id) = Params.get("id").and_then(Value::as_u64) {
					if let (Ok(mut Guard), Some(Source)) =
						(QuickOpenInstances.lock(), Params.as_object())
					{
						let Entry =
							Guard.entry(Id).or_insert_with(|| json!({}));

						if let Some(Target) = Entry.as_object_mut() {
							for (Key, Value_) in Source {
								Target.insert(Key.clone(), Value_.clone());
							}
						}
					}
				}

				Ok(json!(null))
			})
		},

		"setItems" | "setError" => {
			let Field = match MethodName {
				"setItems" => "items",

				_ => "error",
			};

			effect!(run_time, {
				let _ = run_time;

				let Id = Parameters.get(0).and_then(Value::as_u64);

				let Payload = Parameters.get(1).cloned().unwrap_or(Value::Null);

				if let (Some(Id), Ok(mut Guard)) =
					(Id, QuickOpenInstances.lock())
				{
					let Entry = Guard.entry(Id).or_insert_with(|| json!({}));

					if let Some(Target) = Entry.as_object_mut() {
						Target.insert(Field.to_string(), Payload);
					}
				}

				Ok(json!(null))
			})
		},

		"MainThreadQuickOpenShape.dispose" | "dispose" => {
			effect!(run_time, {
				let _ = run_time;

				if let Some(Id) = Parameters.get(0).and_then(Value::as_u64) {
					if let Ok(mut Guard) = QuickOpenInstances.lock() {
						Guard.remove(&Id);
					}
				}

				Ok(json!(null))
			})
		},

		"MainThreadQuickOpenShape.show" | "show" => {
			effect!(run_time, {
				let Id = Parameters.get(0).and_then(Value::as_u64).unwrap_or(0);

				let State = QuickOpenInstances
					.lock()
					.ok()
					.and_then(|Guard| Guard.get(&Id).cloned())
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
					crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
						&run_time.Environment,

						"sky://quickpick/show",

						json!({ "Items": Items, "Options": Options }),
					)
					.await
					.unwrap_or(Value::Null);

				let List = Items.as_array().cloned().unwrap_or_default();

				match &Selected {
					Value::Object(_) => {
						match QuickPickIndex(&List, &Selected) {
							Some(Index) => Ok(json!(Index)),

							None => Ok(json!(null)),
						}
					},

					Value::Array(Selections) => {
						let Indices:Vec<Value> = Selections
							.iter()
							.filter_map(|Entry| {
								QuickPickIndex(&List, Entry)
									.map(|Index| json!(Index))
							})
							.collect();

						Ok(json!(Indices))
					},

					Value::Number(Number) => Ok(json!(Number)),

					_ => Ok(json!(null)),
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
					crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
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
