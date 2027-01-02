//! # LibraryMountain::Environment::Interface::UserInterfaceProvider::Contract::ImplProvider: shows a message to the user with a given severity and optional action buttons

#[async_trait]
impl Provider::UserInterfaceProviderTrait for MountainEnvironment {
	/// Shows a message to the user with a given severity and optional action
	/// buttons.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the request
	/// fails or times out.
	async fn ShowMessage(
		&self,

		Severity: Severity::DTOSeverityEnum,

		Message: String,

		Options: Option<Value>,
	) -> Result<Option<String>, Error_Common::ErrorCommon> {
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

	/// Shows a dialog for opening files or folders.
	///
	/// Sends the DTO options to Sky's `sky://dialog/open` handler first and
	/// falls back to the local `tauri-plugin-dialog` picker when the Sky
	/// request fails.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the dialog
	/// task fails and `SerializationError` when Sky's reply is not a path list.
	async fn ShowOpenDialog(
		&self,

		Options: Option<OpenDialog::DTOOpenDialog>,
	) -> Result<Option<Vec<PathBuf>>, Error_Common::ErrorCommon> {
		dev_log!("window", "[UserInterfaceProvider] Showing open dialog.");

		let OptionsValue =
			serde_json::to_value(&Options).unwrap_or(Value::Null);

		match SendUserInterfaceRequest(
			self,
			SkyEvent::Enum::DialogOpen.AsStr(),
			json!({ "args": [OptionsValue] }),
		)
		.await
		{
			Ok(Value::Null) => Ok(None),

			Ok(Value::Array(Items)) => {
				let mut Resolved = Vec::with_capacity(Items.len());

				for Item in &Items {
					match Path_Of_Value(Item) {
						Some(Path) => Resolved.push(Path),

						None => {
							return Err(
								Error_Common::ErrorCommon::SerializationError {
									Description: format!(
										"Failed to deserialize open dialog response: unexpected item {}",
										Item
									),
								},
							);
						},
					}
				}

				match Resolved.is_empty() {
					true => Ok(None),

					false => Ok(Some(Resolved)),
				}
			},

			Ok(Other) => {
				Err(Error_Common::ErrorCommon::SerializationError {
					Description: format!(
						"Failed to deserialize open dialog response: {}",
						Other
					),
				})
			},

			Err(Error) => {
				dev_log!(
					"window",
					"warn: [UserInterfaceProvider] open dialog via Sky failed: {}; using native dialog",
					Error
				);

				ShowOpenDialogNative(self, Options).await
			},
		}
	}

	/// Shows a dialog for saving a file.
	///
	/// Sends the DTO options to Sky's `sky://dialog/save` handler first and
	/// falls back to the local `tauri-plugin-dialog` picker when the Sky
	/// request fails.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the dialog
	/// task fails and `SerializationError` when Sky's reply is not a path.
	async fn ShowSaveDialog(
		&self,

		Options: Option<SaveDialog::DTOSaveDialog>,
	) -> Result<Option<PathBuf>, Error_Common::ErrorCommon> {
		dev_log!("window", "[UserInterfaceProvider] Showing save dialog.");

		let OptionsValue =
			serde_json::to_value(&Options).unwrap_or(Value::Null);

		match SendUserInterfaceRequest(
			self,
			SkyEvent::Enum::DialogSave.AsStr(),
			json!({ "args": [OptionsValue] }),
		)
		.await
		{
			Ok(Value::Null) => Ok(None),

			Ok(Other) => {
				match Path_Of_Value(&Other) {
					Some(Path) => Ok(Some(Path)),

					None => {
						Err(Error_Common::ErrorCommon::SerializationError {
							Description: format!(
								"Failed to deserialize save dialog response: {}",
								Other
							),
						})
					},
				}
			},

			Err(Error) => {
				dev_log!(
					"window",
					"warn: [UserInterfaceProvider] save dialog via Sky failed: {}; using native dialog",
					Error
				);

				ShowSaveDialogNative(self, Options).await
			},
		}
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

		Item: Vec<QuickPickItem::DTOQuickPickItem>,

		Options: Option<QuickPick::DTOQuickPick>,
	) -> Result<Option<Vec<String>>, Error_Common::ErrorCommon> {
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

		QuickPickSelection(
			SendUserInterfaceRequest(
				self,
				SkyEvent::Enum::QuickPickShow.AsStr(),
				Payload,
			)
			.await?,
		)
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

		Options: Option<InputBox::DTOInputBoxRowType>,
	) -> Result<Option<String>, Error_Common::ErrorCommon> {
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
			Error_Common::ErrorCommon::SerializationError {
				Description: format!(
					"Failed to deserialize input box response: {}",
					Error
				),
			}
		})
	}
}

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

use super::super::{
	super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Dialogs::{
		ShowOpenDialogNative::Fn as ShowOpenDialogNative,
		ShowSaveDialogNative::Fn as ShowSaveDialogNative,
	},
	QuickPick::QuickPickSelection::Fn as QuickPickSelection,
	Request::{
		Path_Of_Value::Fn as Path_Of_Value,
		SendUserInterfaceRequest::Fn as SendUserInterfaceRequest,
	},
};
use crate::dev_log;
