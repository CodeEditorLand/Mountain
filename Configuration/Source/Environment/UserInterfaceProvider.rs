//! # Mountain::Environment::UserInterfaceProvider
//!
//! ## What this is
//!
//! `UserInterfaceProvider` for `MountainEnvironment`: blocking UI operations
//! (ShowMessage, ShowOpenDialog, ShowSaveDialog, ShowQuickPick, ShowInputBox)
//! follow a request/response pattern — UUID id, oneshot sender stored in
//! `PendingUserInterfaceRequest`, Sky event emitted, 300 s timeout — and the
//! shared `SendUserInterfaceRequest` helper serves effect creators.
//!
//! ## What it refuses
//!
//! - A timed-out or dropped response: error; dialog/driver failures propagate.

use std::path::PathBuf;

use Common::{
	Error::Common,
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

// Still pending: custom dialog buttons/layouts, dialog position + sizing,
// modal vs non-modal, accessibility (screen reader), theming (dark/light
// auto), async progress reporting, custom input validation (regex).
// Implemented below: message dialogs, open/save dialogs with filter lists
// and multi-select, quick pick and input box over the request/response
// channel.

#[derive(Serialize, Clone)]
struct UserInterfaceRequest<TPayload:Serialize + Clone> {
	pub RequestIdentifier:String,

	pub Payload:TPayload,
}

#[async_trait]
impl Provider::Trait for MountainEnvironment {
	/// Shows a message to the user with a given severity and optional action
	/// buttons.
	async fn ShowMessage(
		&self,

		Severity:Severity::Enum,

		Message:String,

		Options:Option<Value>,
	) -> Result<Option<String>, Common::Enum> {
		dev_log!(
			"window",
			"[UserInterfaceProvider] Showing interactive message: {}",
			Message
		);

		// camelCase wire shape per the project-wide audit. Sky's listener
		// at `SkyBridge.ts:2444` already tolerates both casings via the
		// `?? severity` fallbacks; emit camelCase as the canonical form.
		let Payload = json!({ "severity": Severity, "message": Message, "options": Options });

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
	async fn ShowOpenDialog(
		&self,

		Options:Option<OpenDialog::Struct>,
	) -> Result<Option<Vec<PathBuf>>, Common::Enum> {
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
				Common::Enum::UserInterfaceInteraction {
					Reason:format!("Dialog task failed: {}", Error),
				}
			})?;

		Ok(PickedPaths.map(|paths| {
			paths.into_iter().filter_map(|p| p.into_path().ok()).collect()
		}))
	}

	/// Shows a dialog for saving a file using the tauri-plugin-dialog.
	async fn ShowSaveDialog(
		&self,

		Options:Option<SaveDialog::Struct>,
	) -> Result<Option<PathBuf>, Common::Enum> {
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
					Common::Enum::UserInterfaceInteraction {
						Reason:format!("Dialog task failed: {}", Error),
					}
				})?;

		Ok(PickedFile.and_then(|p| p.into_path().ok()))
	}

	/// Shows a quick pick list to the user.
	async fn ShowQuickPick(
		&self,

		Items:Vec<QuickPickItem::Struct>,

		Options:Option<QuickPick::Struct>,
	) -> Result<Option<Vec<String>>, Common::Enum> {
		dev_log!(
			"window",
			"[UserInterfaceProvider] Showing quick pick with {} items.",
			Items.len()
		);

		// camelCase wire shape per project-wide audit.
		let Payload = json!({ "items": Items, "options": Options });

		// Use the Sky-listener-aligned channel (`sky://quickpick/show`).
		// The legacy `UIShowQuickPickRequest` channel
		// (`sky://ui/show-quick-pick-request`) had no Sky listener and
		// every emit silently disappeared.
		let ResponseValue = SendUserInterfaceRequest(
			self,
			SkyEvent::Enum::QuickPickShow.AsStr(),
			Payload,
		)
		.await?;

		serde_json::from_value(ResponseValue).map_err(|Error| {
			Common::Enum::SerializationError {
				Description:format!(
					"Failed to deserialize quick pick response: {}",
					Error
				),
			}
		})
	}

	/// Shows an input box to solicit a string input from the user.
	async fn ShowInputBox(
		&self,

		Options:Option<InputBox::Struct>,
	) -> Result<Option<String>, Common::Enum> {
		dev_log!("window", "[UserInterfaceProvider] Showing input box.");

		// Use the Sky-listener-aligned channel (`sky://input-box/show`).
		// The legacy `UIShowInputBoxRequest` channel
		// (`sky://ui/show-input-box-request`) had no Sky listener.
		let ResponseValue = SendUserInterfaceRequest(
			self,
			SkyEvent::Enum::InputBoxShow.AsStr(),
			Options,
		)
		.await?;

		serde_json::from_value(ResponseValue).map_err(|Error| {
			Common::Enum::SerializationError {
				Description:format!(
					"Failed to deserialize input box response: {}",
					Error
				),
			}
		})
	}
}

// --- Internal Helper Functions ---

/// Sends a UI request to the Sky (Tauri) frontend and waits for a response.
///
/// This is the core request–response primitive used by both the
/// `UserInterfaceProvider` trait methods (`ShowMessage`, `ShowQuickPick`,
/// `ShowInputBox`) and external effect creators (`applyEdit`,
/// `showTextDocument`, `Task.Execute`, etc.) that need a blocking UI
/// interaction rather than a fire-and-forget emit.
///
/// # Flow
///
/// 1. Generates a UUID-based request identifier.
/// 2. Inserts a `tokio::sync::oneshot::Sender` into
///    `ApplicationState.UI.PendingUserInterfaceRequest`.
/// 3. Emits a Tauri event with the identifier and payload.
/// 4. Await the oneshot with a 300‑second timeout; the frontend resolves it via
///    `DispatchLogic::ResolveUIRequest`.
///
/// # Returns
///
/// - `Ok(Value)` — the JSON value returned by the Sky UI.
/// - `Err(Error::Common::Enum::UserInterfaceInteraction)` — if the channel was
///   dropped, the event emission failed, or the request timed out.
pub(crate) async fn SendUserInterfaceRequest<TPayload:Serialize + Clone>(
	Environment:&MountainEnvironment,

	EventName:&str,

	Payload:TPayload,
) -> Result<Value, Common::Enum> {
	let RequestIdentifier = Uuid::new_v4().to_string();

	let (Sender, Receiver) = tokio::sync::oneshot::channel();

	{
		let mut PendingRequestsGuard =
			Environment.ApplicationState.UI.PendingUserInterfaceRequest.lock();

		PendingRequestsGuard.insert(RequestIdentifier.clone(), Sender);
	}

	let EventPayload = UserInterfaceRequest {
		RequestIdentifier:RequestIdentifier.clone(),

		Payload,
	};

	Environment.ApplicationHandle.emit(EventName, EventPayload).map_err(
		|Error| {
			Common::Enum::UserInterfaceInteraction {
				Reason:format!(
					"Failed to emit UI request '{}': {}",
					EventName,
					Error.to_string()
				),
			}
		},
	)?;

	match timeout(Duration::from_secs(300), Receiver).await {
		Ok(Ok(Ok(Value))) => Ok(Value),

		Ok(Ok(Err(Error))) => Err(Error),

		Ok(Err(_)) => {
			Err(Common::Enum::UserInterfaceInteraction {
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

			Err(Common::Enum::UserInterfaceInteraction {
				Reason:format!(
					"UI request timed out for request ID: {}",
					RequestIdentifier
				),
			})
		},
	}
}
