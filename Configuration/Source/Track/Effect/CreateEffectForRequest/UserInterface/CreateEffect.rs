//! # LibraryMountain::Track::Effect::CreateEffectForRequest::UserInterface::CreateEffect: user-interface effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   handles `UserInterface.ShowMessage`, `ShowQuickPick`, `ShowInputBox`,
//!   `ShowOpenDialog`, `ShowSaveDialog`, the extension-facing message and
//!   quick-pick/input-box/dialog names and `withProgress`; returns `None`
//!   otherwise.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`).
//! - Refuses an unparseable dialog or quick-pick object by logging a warning
//!   and using the DTO default (mechanism: `match` on
//!   `serde_json::from_value`).
//! - `showMessage` returns the selected action's numeric handle/index or `null`
//!   when dismissed or unmatched; `showInformationMessage` /
//!   `showWarningMessage` / `showErrorMessage` return the selected action
//!   title.
//!
//! ## Limits
//!
//! - Does not cover every method under the `UserInterface.` prefix; an unlisted
//!   method fails in the dispatcher.
//! - Drops quick-pick items that fail to deserialize instead of rejecting the
//!   request.
//! - Does not report deserialization fallbacks to the caller.

/// Builds the effect for a user-interface method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to the provider result or an error string.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"UserInterface.ShowQuickPick" | "showQuickPick" => {
			effect!(run_time, {
				let provider: Arc<dyn Provider::UserInterfaceProviderTrait> =
					run_time.Environment.Require();

				let items = M!(Parameters
					|> Key(0)
					|> Listed
					|> Clone
					|> Default)
				.into_iter()
				.filter_map(|v| {
					let v =
						if v.is_string() { json!({ "label": v }) } else { v };

					serde_json::from_value::<
						Common::UserInterface::DTO::QuickPickItem::DTOQuickPickItem,
					>(v)
					.ok()
				})
				.collect::<Vec<_>>();

				let options = super::Parameters::DialogOptionsOf::Fn::<
					Common::UserInterface::DTO::QuickPick::DTOQuickPick,
				>(
					&Parameters.get(1).cloned().unwrap_or(Value::Null),
					"QuickPick::DTOQuickPick",
				);

				M!(provider
					.ShowQuickPick(items, options)
					.await
					.map(|selected_items| json!(selected_items))
					|> Text)
			})
		},

		"UserInterface.ShowInputBox" | "showInputBox" => {
			effect!(run_time, {
				let provider: Arc<dyn Provider::UserInterfaceProviderTrait> =
					run_time.Environment.Require();

				let options = super::Parameters::DialogOptionsOf::Fn::<
					Common::UserInterface::DTO::InputBox::DTOInputBoxRowType,
				>(
					&Parameters, "InputBox::DTOInputBoxRowType"
				);

				M!(provider
					.ShowInputBox(options)
					.await
					.map(|input_opt| json!(input_opt))
					|> Text)
			})
		},

		"UserInterface.ShowOpenDialog" | "showOpenDialog" => {
			effect!(run_time, {
				let provider: Arc<dyn Provider::UserInterfaceProviderTrait> =
					run_time.Environment.Require();

				let options = super::Parameters::DialogOptionsOf::Fn::<
					Common::UserInterface::DTO::OpenDialog::DTOOpenDialog,
				>(
					&Parameters, "OpenDialog::DTOOpenDialog"
				);

				M!(provider
					.ShowOpenDialog(options)
					.await
					.map(|path_buf_opt| json!(path_buf_opt))
					|> Text)
			})
		},

		"UserInterface.ShowSaveDialog" | "showSaveDialog" => {
			effect!(run_time, {
				let provider: Arc<dyn Provider::UserInterfaceProviderTrait> =
					run_time.Environment.Require();

				let options = super::Parameters::DialogOptionsOf::Fn::<
					Common::UserInterface::DTO::SaveDialog::DTOSaveDialog,
				>(
					&Parameters, "SaveDialog::DTOSaveDialog"
				);

				M!(provider
					.ShowSaveDialog(options)
					.await
					.map(|path_buf_opt| json!(path_buf_opt))
					|> Text)
			})
		},

		// MainThreadMessageServiceShape.$showMessage(severity, message,
		// options, commands) and `UserInterface.ShowMessage`. The ext host
		// expects a numeric handle/index into `commands`, not the selected
		// title.
		"UserInterface.ShowMessage" | "showMessage" => {
			effect!(run_time, {
				let provider: Arc<dyn Provider::UserInterfaceProviderTrait> =
					run_time.Environment.Require();

				let (Severity_, Message, mut Options) = if Parameters
					.is_object()
				{
					(
						super::Mapping::SeverityOf::Fn(
							Parameters.get("severity").unwrap_or(&Value::Null),
						),
						Parameters
							.get("message")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string(),
						Parameters
							.get("options")
							.cloned()
							.unwrap_or(Value::Null),
					)
				} else {
					(
						super::Mapping::SeverityOf::Fn(
							Parameters.get(0).unwrap_or(&Value::Null),
						),
						StringAt(&Parameters, 1),
						Parameters.get(2).cloned().unwrap_or(Value::Null),
					)
				};

				let Commands =
					super::Parameters::MessageCommandsOf::Fn(&Parameters);

				if !Commands.is_empty() {
					let Actions = ActionTitles::Fn(&Commands);

					if Options.is_null() {
						Options = json!({});
					}

					if let Some(Object) = Options.as_object_mut() {
						Object.insert("Actions".to_string(), json!(Actions));
					}
				}

				let Selected = M!(provider
					.ShowMessage(
						Severity_,

						Message,

						if Options.is_null() {
							None
						} else {
							Some(Options)
						},
					)
					.await
					|> Text)?;

				match Selected {
					Some(Selected) => {
						let Handle = ActionHandle::Fn(&Commands, &Selected);

						Ok(Handle.map_or(Value::Null, |Handle| json!(Handle)))
					},

					None => {
						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:UserInterface",
							),
						)
					},
				}
			})
		},

		// Extension API names: showInformationMessage / showWarningMessage /
		// showErrorMessage(message, ...items). Items become action buttons.
		"showInformationMessage"
		| "showWarningMessage"
		| "showErrorMessage" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let provider: Arc<dyn Provider::UserInterfaceProviderTrait> =
					run_time.Environment.Require();

				let Message = StringAt(&Parameters, 0);

				let Severity_ = match MethodNameOwned.as_str() {
					"showWarningMessage" => Severity::DTOSeverityEnum::Warning,
					"showErrorMessage" => Severity::DTOSeverityEnum::Error,
					_ => Severity::DTOSeverityEnum::Info,
				};

				let Items: Vec<Value> = Parameters
					.as_array()
					.map(|Array| ActionTitles::Fn(&Array[1..]))
					.unwrap_or_default();

				let Options = if Items.is_empty() {
					None
				} else {
					Some(json!({ "Actions": Items }))
				};

				M!(provider
					.ShowMessage(Severity_, Message, Options)
					.await
					.map(|selected| json!(selected))
					|> Text)
			})
		},

		// `window.withProgress(options, task)` shim: open a progress entry in
		// the workbench and return its id so the caller can report/end it.
		"withProgress" => {
			effect!(run_time, {
				let Options =
					Parameters.get(0).cloned().unwrap_or_else(|| json!({}));

				let Title = Options
					.get("title")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Location = Options
					.get("location")
					.cloned()
					.unwrap_or(json!("notification"));

				let Cancellable = Options
					.get("cancellable")
					.and_then(Value::as_bool)
					.unwrap_or(false);

				let ID = crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::NewID::Fn::Fn(
					"progress",
				);

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,
					"sky://progress/begin",
					json!({
						"cancellable": Cancellable,
						"id": ID,
						"location": Location,
						"title": Title,
					}),
				);

				Ok(json!(ID))
			})
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn DialogOptionsOf_Deserializes_And_Falls_Back_To_Default() {
		let Options = super::super::Parameters::DialogOptionsOf::Fn::<
			Common::UserInterface::DTO::QuickPick::DTOQuickPick,
		>(
			&json!([{ "canPickMany": true, "title": "Pick" }]),
			"QuickPick::DTOQuickPick",
		)
		.expect("object options");

		assert_eq!(Options.CanPickMany, Some(true));

		assert_eq!(Options.Title.as_deref(), Some("Pick"));

		// Malformed field types fall back to the DTO default.
		let Fallback = super::super::Parameters::DialogOptionsOf::Fn::<
			Common::UserInterface::DTO::QuickPick::DTOQuickPick,
		>(
			&json!([{ "canPickMany": "yes" }]),
			"QuickPick::DTOQuickPick",
		)
		.expect("malformed object still yields a DTO");

		assert_eq!(Fallback.CanPickMany, None);

		assert!(
			super::super::Parameters::DialogOptionsOf::Fn::<
				Common::UserInterface::DTO::QuickPick::DTOQuickPick,
			>(&json!(["not-an-object"]), "QuickPick::DTOQuickPick",)
			.is_none()
		);
	}

	#[test]
	fn MessageCommandsOf_Reads_Named_And_Positional_Commands() {
		assert_eq!(
			super::super::Parameters::MessageCommandsOf::Fn(
				&json!({ "commands": ["a", "b"] })
			),
			vec![json!("a"), json!("b")]
		);

		assert_eq!(
			super::super::Parameters::MessageCommandsOf::Fn(&json!([
				1,
				"message",
				{},
				["x"]
			])),
			vec![json!("x")]
		);

		assert!(
			super::super::Parameters::MessageCommandsOf::Fn(
				&json!({ "message": "m" })
			)
			.is_empty()
		);
	}

	use serde_json::json;

	use super::*;
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	UserInterface::{DTO::Severity, Provider},
};

use serde_json::{Value, json};

use tauri::{Emitter, Runtime};

use crate::{
	RPC::Cocoon::CocoonService::Protocol::GenericRequest::WindowDialogs::Dialog::ShowMessage::{
		ActionHandle,
		ActionTitles,
	},
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::Text::StringAt::Fn as StringAt,
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
};
