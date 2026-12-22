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
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{StringAt, StringAtOr},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Maps a severity string or numeric enum to the provider's severity.
fn SeverityOf(Value_:&Value) -> Severity::Enum {

	match Value_ {
		Value::Number(Number) => match Number.as_u64() {
			Some(2) => Severity::Enum::Warning,

			Some(3) => Severity::Enum::Error,

			_ => Severity::Enum::Info,
		},

		Value::String(Text) => match Text.as_str() {
			"warning" | "warn" => Severity::Enum::Warning,

			"error" => Severity::Enum::Error,

			_ => Severity::Enum::Info,
		},

		_ => Severity::Enum::Info,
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
		"UserInterface.ShowMessage" => {
			effect!(run_time, {
				let Parameters = Parameters.clone();

				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let severity_str = StringAtOr(&Parameters, 0, "info");

				let message = StringAt(&Parameters, 1);

				let options = Parameters.get(2).cloned();

				let severity = match severity_str.as_str() {
					"warning" => Severity::Enum::Warning,
					"error" => Severity::Enum::Error,
					_ => Severity::Enum::Info,
				};

				M!(provider
					.ShowMessage(severity, message, options)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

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
					let v = if v.is_string() {
						json!({ "label": v })
					} else {
						v
					};

					serde_json::from_value::<
						Common::UserInterface::DTO::QuickPickItem::Struct,
					>(v)
					.ok()
				})
				.collect::<Vec<_>>();

				let options = Parameters.get(1).and_then(|V| {
					if V.is_object() {
						match serde_json::from_value::<
							Common::UserInterface::DTO::QuickPick::Struct,
						>(V.clone())

						{
							Ok(dto) => Some(dto),
							Err(e) => {
								dev_log!(
									"ipc",

									"warn: Failed to deserialize \
									 QuickPick::Struct: {}",
									e
								);

								Some(Default::default())
							},
						}
					} else {
						None
					}
				});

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

				let options = match Parameters.get(0) {
					Some(Value::Object(obj)) => {
						match serde_json::from_value::<
							Common::UserInterface::DTO::InputBox::Struct,
						>(Value::Object(
							obj.clone(),
						)) {
							Ok(dto) => Some(dto),
							Err(e) => {
								dev_log!(
									"ipc",

									"warn: Failed to deserialize \
									 InputBox::Struct: {}",
									e
								);

								Some(Common::UserInterface::DTO::InputBox::Struct::default())
							},
						}
					},

					_ => None,
				};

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

				let options = match Parameters.get(0) {
					Some(Value::Object(obj)) => {
						match serde_json::from_value::<
							Common::UserInterface::DTO::OpenDialog::Struct,
						>(Value::Object(
							obj.clone(),
						)) {
							Ok(dto) => Some(dto),
							Err(e) => {
								dev_log!(
									"ipc",

									"warn: Failed to deserialize \
									 OpenDialog::Struct: {}",
									e
								);

								Some(Default::default())
							},
						}
					},

					_ => None,
				};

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

				let options = match Parameters.get(0) {
					Some(Value::Object(obj)) => {
						match serde_json::from_value::<
							Common::UserInterface::DTO::SaveDialog::Struct,
						>(Value::Object(
							obj.clone(),
						)) {
							Ok(dto) => Some(dto),
							Err(e) => {
								dev_log!(
									"ipc",

									"warn: Failed to deserialize \
									 SaveDialog::Struct: {}",
									e
								);

								Some(Default::default())
							},
						}
					},

					_ => None,
				};

				M!(provider
					.ShowSaveDialog(options)
					.await
					.map(|path_buf_opt| json!(path_buf_opt))
					|> Text)
			})
		},

		// MainThreadMessageServiceShape.$showMessage(severity, message,
		// options, commands).
		"showMessage" => {
			effect!(run_time, {
				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let Severity_ =
					SeverityOf(Parameters.get(0).unwrap_or(&Value::Null));

				let Message = StringAt(&Parameters, 1);

				let mut Options =
					Parameters.get(2).cloned().unwrap_or(Value::Null);

				if let Some(Commands) = Parameters.get(3).and_then(Value::as_array)

				{
					if !Commands.is_empty() {
						let Actions:Vec<Value> = Commands
							.iter()
							.map(|Entry| {
								if Entry.is_string() {
									json!({ "title": Entry })
								} else {
									Entry.clone()
								}
							})
							.collect();

						if Options.is_null() {
							Options = json!({});
						}

						if let Some(Object) = Options.as_object_mut() {
							Object.insert(
								"Actions".to_string(),

								json!(Actions),
							);
						}
					}
				}

				M!(provider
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
					.map(|_| json!(null))
					|> Text)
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
					.map(|Array| {
						Array
							.iter()
							.skip(1)
							.map(|Entry| {
								if Entry.is_string() {
									json!({ "title": Entry })
								} else {
									Entry.clone()
								}
							})
							.collect()
					})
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

				let Stamp = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|D| D.as_millis())
					.unwrap_or(0);

				let ID = format!("progress-{}", Stamp);

				let _ = run_time
					.Environment
					.ApplicationHandle
					.emit(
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
