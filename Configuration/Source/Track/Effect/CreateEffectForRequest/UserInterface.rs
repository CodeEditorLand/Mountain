//! # LibraryMountain::Track::Effect::CreateEffectForRequest::UserInterface: UI methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for the `UserInterface.` prefix and
//!   the extension-facing message, quick-pick, input-box, dialog and progress
//!   method names (`showMessage`, `showInformationMessage`,
//!   `showWarningMessage`, `showErrorMessage`, `showQuickPick`, `showInputBox`,
//!   `showOpenDialog`, `showSaveDialog`, `withProgress`).
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `UserInterface.ShowMessage`, `ShowQuickPick`,
//!   `ShowInputBox`, `ShowOpenDialog` and `ShowSaveDialog`; returns `None`
//!   otherwise.
//! - Refuses `Window.*` methods by not claiming them: `Matches` checks only the
//!   `UserInterface.` prefix (mechanism: `starts_with`), so they reach
//!   `WindowUI`.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses an unparseable dialog or quick-pick object by logging a warning
//!   and using the DTO default (mechanism: `match` on
//!   `serde_json::from_value`).
//! - `showMessage` (MainThreadMessageServiceShape.$showMessage) accepts both
//!   the Relay object shape `{ severity, message, options, commands }` and the
//!   positional `[severity, message, options, commands]` shape, normalizes the
//!   commands to `{ title }` action objects in `options.Actions` and returns
//!   the selected action's numeric handle/index (its `handle` field when
//!   present, otherwise its position in `commands`) or `null` when dismissed or
//!   unmatched. The ext host's `$showMessage` reply is `number | undefined` and
//!   indexes the original command list with it.
//! - `showInformationMessage` / `showWarningMessage` / `showErrorMessage`
//!   return the selected action title (the extension-facing API contract),
//!   while `showMessage` returns the numeric handle.
//!
//! ## Limits
//!
//! - Does not cover every method under the `UserInterface.` prefix; an unlisted
//!   method fails in the dispatcher.
//! - Drops quick-pick items that fail to deserialize instead of rejecting the
//!   request.
//! - Does not report deserialization fallbacks to the caller.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is a user-interface method.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Matches("UserInterface", MethodName)
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	UserInterface::{DTO::Severity, Provider},
};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	RPC::CocoonService::GenericRequest::WindowDialogs::ShowMessage::{
		ActionHandle,
		ActionTitles,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::StringAt,
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Maps a severity string or numeric enum to the provider's severity.
fn SeverityOf(Value_:&Value) -> Severity::Enum {
	match Value_ {
		Value::Number(Number) => {
			match Number.as_u64() {
				Some(2) => Severity::Enum::Warning,

				Some(3) => Severity::Enum::Error,

				_ => Severity::Enum::Info,
			}
		},

		Value::String(Text) => {
			match Text.as_str() {
				"warning" | "warn" => Severity::Enum::Warning,

				"error" => Severity::Enum::Error,

				_ => Severity::Enum::Info,
			}
		},

		_ => Severity::Enum::Info,
	}
}

/// Deserializes the optional options object at positional index 0 into the DTO
/// `T`, logging a warning and falling back to `T::default()` when the object
/// is malformed. Returns `None` when argument 0 is absent or not an object.
fn DialogOptionsOf<T>(Parameters:&Value, Label:&str) -> Option<T>
where
	T: serde::de::DeserializeOwned + Default, {
	let Value::Object(Object) = Parameters.get(0)? else {
		return None;
	};

	match serde_json::from_value::<T>(Value::Object(Object.clone())) {
		Ok(dto) => Some(dto),

		Err(Error) => {
			dev_log!("ipc", "warn: Failed to deserialize {}: {}", Label, Error);

			Some(T::default())
		},
	}
}

/// Reads the optional actions list from a message payload: the named Relay
/// `commands` array or the positional index 3.
fn MessageCommandsOf(Parameters:&Value) -> Vec<Value> {
	match Parameters {
		Value::Object(Object) => {
			Object
				.get("commands")
				.or_else(|| Object.get("items"))
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
		},

		_ => {
			Parameters
				.get(3)
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
		},
	}
}

/// Builds the effect for a user-interface method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to the provider result or an error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"UserInterface.ShowQuickPick" | "showQuickPick" => {
			effect!(run_time, {
				let provider:Arc<dyn Provider::Trait> =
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
						Common::UserInterface::DTO::QuickPickItem::Struct,
					>(v)
					.ok()
				})
				.collect::<Vec<_>>();

				let options = DialogOptionsOf::<
					Common::UserInterface::DTO::QuickPick::Struct,
				>(
					&Parameters.get(1).cloned().unwrap_or(Value::Null),
					"QuickPick::Struct",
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
				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let options = DialogOptionsOf::<
					Common::UserInterface::DTO::InputBox::Struct,
				>(&Parameters, "InputBox::Struct");

				M!(provider
					.ShowInputBox(options)
					.await
					.map(|input_opt| json!(input_opt))
					|> Text)
			})
		},

		"UserInterface.ShowOpenDialog" | "showOpenDialog" => {
			effect!(run_time, {
				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let options =
					DialogOptionsOf::<
						Common::UserInterface::DTO::OpenDialog::Struct,
					>(&Parameters, "OpenDialog::Struct");

				M!(provider
					.ShowOpenDialog(options)
					.await
					.map(|path_buf_opt| json!(path_buf_opt))
					|> Text)
			})
		},

		"UserInterface.ShowSaveDialog" | "showSaveDialog" => {
			effect!(run_time, {
				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let options =
					DialogOptionsOf::<
						Common::UserInterface::DTO::SaveDialog::Struct,
					>(&Parameters, "SaveDialog::Struct");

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
				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let (Severity_, Message, mut Options) = if Parameters
					.is_object()
				{
					(
						SeverityOf(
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
						SeverityOf(Parameters.get(0).unwrap_or(&Value::Null)),
						StringAt(&Parameters, 1),
						Parameters.get(2).cloned().unwrap_or(Value::Null),
					)
				};

				let Commands = MessageCommandsOf(&Parameters);

				if !Commands.is_empty() {
					let Actions = ActionTitles(&Commands);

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
						let Handle = ActionHandle(&Commands, &Selected);

						Ok(Handle.map_or(Value::Null, |Handle| json!(Handle)))
					},

					None => Ok(Value::Null),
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
				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let Message = StringAt(&Parameters, 0);

				let Severity_ = match MethodNameOwned.as_str() {
					"showWarningMessage" => Severity::Enum::Warning,
					"showErrorMessage" => Severity::Enum::Error,
					_ => Severity::Enum::Info,
				};

				let Items:Vec<Value> = Parameters
					.as_array()
					.map(|Array| ActionTitles(&Array[1..]))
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

				let ID = crate::IPC::WindServiceHandlers::Utilities::NewID::Fn(
					"progress",
				);

				let _ = run_time.Environment.ApplicationHandle.emit(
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
	use serde_json::json;

	use super::*;

	#[test]
	fn DialogOptionsOf_Deserializes_And_Falls_Back_To_Default() {
		let Options =
			DialogOptionsOf::<Common::UserInterface::DTO::QuickPick::Struct>(
				&json!([{ "canPickMany": true, "title": "Pick" }]),
				"QuickPick::Struct",
			)
			.expect("object options");

		assert_eq!(Options.CanPickMany, Some(true));

		assert_eq!(Options.Title.as_deref(), Some("Pick"));

		// Malformed field types fall back to the DTO default.
		let Fallback =
			DialogOptionsOf::<Common::UserInterface::DTO::QuickPick::Struct>(
				&json!([{ "canPickMany": "yes" }]),
				"QuickPick::Struct",
			)
			.expect("malformed object still yields a DTO");

		assert_eq!(Fallback.CanPickMany, None);

		assert!(
			DialogOptionsOf::<Common::UserInterface::DTO::QuickPick::Struct>(
				&json!(["not-an-object"]),
				"QuickPick::Struct",
			)
			.is_none()
		);
	}

	#[test]
	fn MessageCommandsOf_Reads_Named_And_Positional_Commands() {
		assert_eq!(
			MessageCommandsOf(&json!({ "commands": ["a", "b"] })),
			vec![json!("a"), json!("b")]
		);

		assert_eq!(
			MessageCommandsOf(&json!([1, "message", {}, ["x"]])),
			vec![json!("x")]
		);

		assert!(MessageCommandsOf(&json!({ "message": "m" })).is_empty());
	}
}
