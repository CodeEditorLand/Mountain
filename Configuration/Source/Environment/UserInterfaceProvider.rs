//! # LibraryMountain::Environment::UserInterfaceProvider: blocking UI operations
//!
//! ## Contract
//!
//! - `Provider::Trait for MountainEnvironment`: implements `ShowMessage`,
//!   `ShowOpenDialog`, `ShowSaveDialog`, `ShowQuickPick` and `ShowInputBox`.
//! - `ShowMessage`, `ShowQuickPick` and `ShowInputBox` use the request/response
//!   channel: UUID request id, oneshot sender stored in
//!   `PendingUserInterfaceRequest`, Sky event emitted, 300 s timeout.
//! - `ShowQuickPick` normalizes a reply of label strings or selected item
//!   objects (`{ label, description, detail, picked, ... }`) into the selected
//!   labels; a single selection and a multi-selection array are both accepted.
//! - `ShowOpenDialog` and `ShowSaveDialog` drive `tauri-plugin-dialog` in
//!   `tokio::task::spawn_blocking`; `MUST NOT` block the UI thread.
//! - `SendUserInterfaceRequest(<Environment>, <EventName>, <Payload>) ->
//!   Result<Value, Error_Common::Enum>`: the shared request/response primitive
//!   for effect creators.
//! - Refuses emit failure, a closed response channel and timeout with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism:
//!   `map_err`/`match` on `timeout`), a dialog task failure with
//!   `UserInterfaceInteraction`, and malformed quick-pick/input-box JSON with
//!   `Error_Common::Enum::SerializationError` (mechanism: explicit reply-shape
//!   checks for quick picks and `serde_json::from_value` for input boxes).
//!
//! ## Limits
//!
//! - Does not implement custom dialog buttons/layouts, dialog sizing or
//!   position, modal behaviour, accessibility, theming, progress reporting or
//!   input validation.
//! - Non-path `FilePath` dialog results are dropped by `into_path().ok()`.
//! - `ShowMessage` returns only a string response; options are passed through
//!   unvalidated.
//! - A successful response does not remove its `PendingUserInterfaceRequest`
//!   entry; only the timeout path removes it.

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	UserInterface::{
		DTO::{
			InputBox,
			OpenDialog,
			QuickPick,
			QuickPickItem,
			SaveDialog,
			Severity,
		},
		Provider,
	},
};
use async_trait::async_trait;
use serde::Serialize;
use serde_json::{Value, json};
use tauri::Emitter;
use tauri_plugin_dialog::{DialogExt, FilePath};
use tokio::time::{Duration, timeout};
use uuid::Uuid;

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

#[derive(Serialize, Clone)]
/// Wire envelope pairing a UI request id with its payload.
struct UserInterfaceRequest<TPayload:Serialize + Clone> {
	/// UUID of this request.
	pub RequestIdentifier:String,

	/// Event payload sent with the request.
	pub Payload:TPayload,
}

#[async_trait]
impl Provider::Trait for MountainEnvironment {
	/// Shows a message to the user with a given severity and optional action
	/// buttons.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the request
	/// fails or times out.
	async fn ShowMessage(
		&self,

		Severity:Severity::Enum,

		Message:String,

		Options:Option<Value>,
	) -> Result<Option<String>, Error_Common::Enum> {
		dev_log!(
			"window",
			"[UserInterfaceProvider] Showing interactive message: {}",
			Message
		);

		// camelCase wire shape; Sky's listener tolerates both casings and
		// emits camelCase as the canonical form.
		let Payload = json!({ "message": Message, "options": Options, "severity": Severity });

		let ResponseValue = SendUserInterfaceRequest(
			self,
			SkyEvent::Enum::UIShowMessageRequest.AsStr(),
			Payload,
		)
		.await?;

		Ok(ResponseValue.as_str().map(String::from))
	}

	/// Shows a dialog for opening files or folders using the
	/// tauri-plugin-dialog.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the dialog
	/// task fails.
	async fn ShowOpenDialog(
		&self,

		Options:Option<OpenDialog::Struct>,
	) -> Result<Option<Vec<PathBuf>>, Error_Common::Enum> {
		dev_log!("window", "[UserInterfaceProvider] Showing open dialog.");

		let mut Builder = self.ApplicationHandle.dialog().file();

		let (CanSelectMany, CanSelectFolders, CanSelectFiles) = match Options {
			Some(ref opts) => {
				match &opts.Base.Title {
					Some(title) => {
						Builder = Builder.set_title(title);
					},

					None => {},
				}

				match &opts.Base.DefaultPath {
					Some(path_string) => {
						Builder =
							Builder.set_directory(PathBuf::from(path_string));
					},

					None => {},
				}

				match &opts.Base.FilterList {
					Some(filters) => {
						for filter in filters {
							let extensions:Vec<&str> = filter
								.ExtensionList
								.iter()
								.map(AsRef::as_ref)
								.collect();

							Builder =
								Builder.add_filter(&filter.Name, &extensions);
						}
					},

					None => {},
				}

				(
					opts.CanSelectMany.unwrap_or(false),
					opts.CanSelectFolders.unwrap_or(false),
					opts.CanSelectFiles.unwrap_or(true),
				)
			},

			None => (false, false, true),
		};

		let PickedPaths:Option<Vec<FilePath>> =
			tokio::task::spawn_blocking(move || {
				if CanSelectFolders {
					if CanSelectMany {
						Builder.blocking_pick_folders()
					} else {
						Builder.blocking_pick_folder().map(|p| vec![p])
					}
				} else if CanSelectFiles {
					if CanSelectMany {
						Builder.blocking_pick_files()
					} else {
						Builder.blocking_pick_file().map(|p| vec![p])
					}
				} else {
					None
				}
			})
			.await
			.map_err(|Error| {
				Error_Common::Enum::UserInterfaceInteraction {
					Reason:format!("Dialog task failed: {}", Error),
				}
			})?;

		Ok(PickedPaths.map(|paths| {
			paths.into_iter().filter_map(|p| p.into_path().ok()).collect()
		}))
	}

	/// Shows a dialog for saving a file using the tauri-plugin-dialog.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the dialog
	/// task fails.
	async fn ShowSaveDialog(
		&self,

		Options:Option<SaveDialog::Struct>,
	) -> Result<Option<PathBuf>, Error_Common::Enum> {
		dev_log!("window", "[UserInterfaceProvider] Showing save dialog.");

		let mut Builder = self.ApplicationHandle.dialog().file();

		match Options {
			Some(options) => {
				match options.Base.Title {
					Some(title) => {
						Builder = Builder.set_title(title);
					},

					None => {},
				}

				match options.Base.DefaultPath {
					Some(path_string) => {
						let path = PathBuf::from(path_string);

						match path.parent() {
							Some(parent) => {
								Builder = Builder.set_directory(parent);
							},

							None => {},
						}

						match path.file_name().and_then(|n| n.to_str()) {
							Some(file_name) => {
								Builder = Builder.set_file_name(file_name);
							},

							None => {},
						}
					},

					None => {},
				}

				match options.Base.FilterList {
					Some(filters) => {
						for filter in filters {
							let extensions:Vec<&str> = filter
								.ExtensionList
								.iter()
								.map(AsRef::as_ref)
								.collect();

							Builder =
								Builder.add_filter(filter.Name, &extensions);
						}
					},

					None => {},
				}
			},

			None => {},
		}

		let PickedFile =
			tokio::task::spawn_blocking(move || Builder.blocking_save_file())
				.await
				.map_err(|Error| {
					Error_Common::Enum::UserInterfaceInteraction {
						Reason:format!("Dialog task failed: {}", Error),
					}
				})?;

		Ok(PickedFile.and_then(|p| p.into_path().ok()))
	}

	/// Shows a quick pick list to the user.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the request
	/// fails or times out, and `Error_Common::Enum::SerializationError` when
	/// the response is neither a label string, an item object with a string
	/// `label`, nor an array of those.
	async fn ShowQuickPick(
		&self,

		Item:Vec<QuickPickItem::Struct>,

		Options:Option<QuickPick::Struct>,
	) -> Result<Option<Vec<String>>, Error_Common::Enum> {
		dev_log!(
			"window",
			"[UserInterfaceProvider] Showing quick pick with {} items.",
			Item.len()
		);

		// camelCase wire shape.
		let Payload = json!({ "items": Item, "options": Options });

		// Use the Sky-listener-aligned channel (`sky://quickpick/show`).
		// The legacy `UIShowQuickPickRequest` channel
		// (`sky://ui/show-quick-pick-request`) had no Sky listener and
		// every emit silently disappeared.

		let Response = SendUserInterfaceRequest(
			self,
			SkyEvent::Enum::QuickPickShow.AsStr(),
			Payload,
		)
		.await?;

		QuickPickSelection(Response)
	}

	/// Shows an input box to solicit a string input from the user.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the request
	/// fails or times out, and `Error_Common::Enum::SerializationError` when
	/// the response is not a JSON string.
	async fn ShowInputBox(
		&self,

		Options:Option<InputBox::Struct>,
	) -> Result<Option<String>, Error_Common::Enum> {
		dev_log!("window", "[UserInterfaceProvider] Showing input box.");

		// Use the Sky-listener-aligned channel (`sky://input-box/show`).
		// The legacy `UIShowInputBoxRequest` channel
		// (`sky://ui/show-input-box-request`) had no Sky listener.

		serde_json::from_value(
			SendUserInterfaceRequest(
				self,
				SkyEvent::Enum::InputBoxShow.AsStr(),
				Options,
			)
			.await?,
		)
		.map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:format!(
					"Failed to deserialize input box response: {}",
					Error
				),
			}
		})
	}
}

// --- Internal Helper Functions ---

/// Extracts the label from one selected quick-pick item.
///
/// Sky's native `QuickInput` path resolves selected items as objects
/// (`{ label, description, detail, picked, ... }`) while its fallback path
/// resolves plain label strings. Both shapes normalize to the label string
/// this provider's `ShowQuickPick` contract returns.
fn QuickPickLabel(Item:&Value) -> Option<String> {
	match Item {
		Value::String(Label) => Some(Label.clone()),

		Value::Object(Object) => Object
			.get("label")
			.and_then(Value::as_str)
			.map(str::to_string),

		_ => None,
	}
}

/// Normalizes one quick-pick reply into the selected label list.
///
/// A `null` reply is a cancelled pick. A single label string or item object is
/// a one-item selection; an array is a multi-item selection whose entries may
/// each be a label string or an item object. Anything else is malformed and
/// reported as `SerializationError`.
fn QuickPickSelection(
	Response:Value,
) -> Result<Option<Vec<String>>, Error_Common::Enum> {
	let Malformed = |Detail:String| Error_Common::Enum::SerializationError {
		Description:format!(
			"Failed to deserialize quick pick response: {}",
			Detail
		),
	};

	match &Response {
		Value::Null => Ok(None),

		Value::String(Label) => Ok(Some(vec![Label.clone()])),

		Value::Object(_) => {
			match QuickPickLabel(&Response) {
				Some(Label) => Ok(Some(vec![Label])),

				None => Err(Malformed(
					"selected item has no string label".to_string(),
				)),
			}
		},

		Value::Array(Items) => {
			let mut Labels = Vec::with_capacity(Items.len());

			for Item in Items {
				match QuickPickLabel(Item) {
					Some(Label) => Labels.push(Label),

					None => {
						return Err(Malformed(format!(
							"selected item {} has no string label",
							Item
						)));
					},
				}
			}

			Ok(Some(Labels))
		},

		Other => Err(Malformed(format!("unexpected value {}", Other))),
	}
}

/// Sends a UI request to the Sky (Tauri) frontend and waits for a response.
///
/// Used by the `UserInterfaceProvider` trait methods (`ShowMessage`,
/// `ShowQuickPick`, `ShowInputBox`) and by effect creators (`applyEdit`,
/// `showTextDocument`, `Task.Execute`, etc.) that need a blocking UI
/// interaction rather than a fire-and-forget emit.
///
/// Generates a UUID request identifier, stores a `tokio::sync::oneshot::Sender`
/// in `ApplicationState.UI.PendingUserInterfaceRequest`, emits the event with
/// `{RequestIdentifier, Payload}`, and awaits the response with a 300-second
/// timeout. The frontend resolves it via `DispatchLogic::ResolveUIRequest`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails,
/// the response channel closes, or the timeout elapses (which also removes the
/// pending entry). An error delivered on the channel is returned unchanged.
pub(crate) async fn SendUserInterfaceRequest<TPayload:Serialize + Clone>(
	Environment:&MountainEnvironment,

	EventName:&str,

	Payload:TPayload,
) -> Result<Value, Error_Common::Enum> {
	let RequestIdentifier = Uuid::new_v4().to_string();

	let (Sender, Receiver) = tokio::sync::oneshot::channel();

	{
		let mut PendingRequestsGuard =
			Environment.ApplicationState.UI.PendingUserInterfaceRequest.lock();

		PendingRequestsGuard.insert(RequestIdentifier.clone(), Sender);
	}

	Environment
		.ApplicationHandle
		.emit(
			EventName,
			UserInterfaceRequest {
				Payload,

				RequestIdentifier:RequestIdentifier.clone(),
			},
		)
		.map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:format!(
					"Failed to emit UI request '{}': {}",
					EventName,
					Error.to_string()
				),
			}
		})?;

	match timeout(Duration::from_secs(300), Receiver).await {
		Ok(Ok(Ok(Value))) => Ok(Value),

		Ok(Ok(Err(Error))) => Err(Error),

		Ok(Err(_)) => {
			Err(Error_Common::Enum::UserInterfaceInteraction {
				Reason:format!(
					"UI response channel closed for request ID: {}",
					RequestIdentifier
				),
			})
		},

		Err(_) => {
			dev_log!(
				"window",
				"warn: [UserInterfaceProvider] UI request '{}' with ID {} \
				 timed out.",
				EventName,
				RequestIdentifier
			);

			let mut Guard = Environment
				.ApplicationState
				.UI
				.PendingUserInterfaceRequest
				.lock();

			Guard.remove(&RequestIdentifier);

			Err(Error_Common::Enum::UserInterfaceInteraction {
				Reason:format!(
					"UI request timed out for request ID: {}",
					RequestIdentifier
				),
			})
		},
	}
}
