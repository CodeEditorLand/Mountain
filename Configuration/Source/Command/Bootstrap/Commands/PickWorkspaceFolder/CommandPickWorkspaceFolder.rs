//! # LibraryMountain::Command::Bootstrap::Commands::PickWorkspaceFolder::CommandPickWorkspaceFolder: workspace-folder picker command
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Window, RunTime, Argument) -> Pin<Box<dyn
//!   Future<Output = Result<Value, String>> + Send>>`: reads the open folders
//!   from `ApplicationState.Workspace`, asks Sky for a quick-pick selection
//!   through the shared `sky://quickpick/show` request/reply channel, and
//!   returns the picked folder as `{ uri: URI, name, index }`.
//! - Returns `null` when no folders are open, the user cancels, or the picker
//!   fails; `extHostQuickOpen` maps that to `undefined`.
//! - Refuses nothing: picker errors are logged and answered as `null`
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - The URI is unique even when two folders share a display name, so the
//!   picker carries it as `detail` for the reply lookup.

/// Native implementation of VS Code's `_workbench.pickWorkspaceFolder`.
///
/// Reads the open folders from `ApplicationState.Workspace`, asks Sky for a
/// quick-pick selection through the shared `sky://quickpick/show`
/// request/reply channel, and returns the picked folder as
/// `{ uri: URI, name, index }`. Returns `null` when no folders are
/// open, the user cancels, or the picker fails; `extHostQuickOpen` maps that
/// to `undefined`.
pub(in crate::Command::Bootstrap) fn Fn(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	RunTime:Arc<ApplicationRunTime>,

	Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {

	Box::pin(async move {
		dev_log!("commands", "[Native Command] Picking a workspace folder...");

		let Folders = RunTime
			.Environment
			.ApplicationState
			.Workspace
			.GetWorkSpaceFolders();

		if Folders.is_empty() {
			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Command:PickWorkspaceFolder:NoFolders",
				),
			);
		}

		let Items:Vec<Value> = Folders
			.iter()
			.map(|Folder| {
				let mut Item = serde_json::Map::new();

				Item.insert(
					"label".to_string(),

					json!(Folder.GetDisplayName()),
				);

				// The URI is unique even when two folders share a display
				// name, so carry it as `detail` for the reply lookup below.
				Item.insert(
					"detail".to_string(),

					json!(Folder.URI.to_string()),
				);

				if let Some(Parent) = WorkspaceFolderParent::Fn(&Folder.URI) {
					Item.insert("description".to_string(), json!(Parent));
				}

				Value::Object(Item)
			})
			.collect();

		let RequestOptions = PickWorkspaceFolderOptions::Fn(&Argument);

		let mut Options = serde_json::Map::new();

		Options.insert("canPickMany".to_string(), json!(false));

		Options.insert("matchOnDescription".to_string(), json!(true));

		Options.insert(
			"placeHolder".to_string(),

			json!(
				RequestOptions
					.get("placeHolder")
					.or_else(|| RequestOptions.get("placeholder"))
					.or_else(|| RequestOptions.get("PlaceHolder"))
					.and_then(Value::as_str)
					.unwrap_or("Select workspace folder")
			),
		);

		if let Some(Title) = RequestOptions
			.get("title")
			.or_else(|| RequestOptions.get("Title"))
			.and_then(Value::as_str)

		{
			Options.insert("title".to_string(), json!(Title));
		}

		if let Some(IgnoreFocusOut) = RequestOptions
			.get("ignoreFocusOut")
			.or_else(|| RequestOptions.get("IgnoreFocusOut"))
			.and_then(Value::as_bool)

		{
			Options.insert("ignoreFocusOut".to_string(), json!(IgnoreFocusOut));
		}

		let Response = match crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
			&RunTime.Environment,

			SkyEvent::Enum::QuickPickShow.AsStr(),

			json!({ "items": Items, "options": Value::Object(Options) }),
		)
		.await
		{
			Ok(Value) => Value,

			Err(Error) => {
				dev_log!(
					"commands",

					"warn: [Native Command] Workspace folder pick failed: \
					 {}",
					Error
				);

				return Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Command:PickWorkspaceFolder:PickerFailed",
					),
				);
			},
		};

		if Response.is_null() {
			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Command:PickWorkspaceFolder:Cancelled",
				),
			);
		}

		let SelectedLabel = match &Response {
			Value::String(Label) => Some(Label.as_str()),

			Value::Object(Object) => {
				Object.get("label").and_then(Value::as_str)
			},

			_ => None,
		};

		let SelectedDetail = match &Response {
			Value::Object(Object) => {
				Object.get("detail").and_then(Value::as_str)
			},

			_ => None,
		};

		match Folders.iter().find(|Folder| {
			if let Some(Detail) = SelectedDetail {
				if Folder.URI.as_str() == Detail {
					return true;
				}
			}

			match SelectedLabel {
				Some(Label) => Folder.GetDisplayName() == Label,

				None => false,
			}
		}) {
			Some(Folder) => {
				Ok(json!({
					"index": Folder.Index,
					"name": Folder.GetDisplayName(),
					"uri": crate::VSCode::base::common::uri::URI::parse::Fn(Folder.URI.as_str()),
				}))
			},

			None => {
				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Command:PickWorkspaceFolder:SelectionMissing",
					),
				)
			},
		}
	})
}

use std::{future::Future, pin::Pin, sync::Arc};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Environment::Requires::EnvironmentRequires as _,
	IPC::SkyEvent,
};

use serde_json::{Value, json};

use tauri::{AppHandle, WebviewWindow, Wry};

use super::{PickWorkspaceFolderOptions, WorkspaceFolderParent};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
