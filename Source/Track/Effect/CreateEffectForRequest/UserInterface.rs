//! # CreateEffectForRequest::UserInterface: the user-interface methods
//!
//! ## What this is
//!
//! Every method under the `UserInterface.` prefix -
//! `UserInterface.ShowMessage`, `UserInterface.ShowQuickPick` and their
//! siblings.
//!
//! ## What it refuses
//!
//! - A `Window.` claim: this module answers only its own namespace, so
//!   `Window.*` methods fall through to `WindowUI` instead of being claimed
//!   here and dropped. Claiming the prefix without an arm for the method
//!   silently swallowed every `Window.*` call.

/// matches.
pub fn Matches(MethodName:&str) -> bool {
	MethodName.starts_with("UserInterface.")
}

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	UserInterface::{DTO::Severity, Provider},
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{string_at, string_at_or},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Creates effect.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"UserInterface.ShowMessage" => {
			crate::effect!(run_time, {
				let Parameters = Parameters.clone();

				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let severity_str = string_at_or(&Parameters, 0, "info");

				let message = string_at(&Parameters, 1);

				let options = Parameters.get(2).cloned();

				let severity = match severity_str.as_str() {
					"warning" => Severity::Enum::Warning,
					"error" => Severity::Enum::Error,
					_ => Severity::Enum::Info,
				};

				provider
					.ShowMessage(severity, message, options)
					.await
					.map(|_| json!(null))
					.map_err(|e| e.to_string())
			})
		},

		"UserInterface.ShowQuickPick" => {
			crate::effect!(run_time, {
				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let items = Parameters
					.get(0)
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default()
					.into_iter()
					.filter_map(|v| {
						serde_json::from_value::<
							CommonLibrary::UserInterface::DTO::QuickPickItem::Struct,
						>(v)
						.ok()
					})
					.collect::<Vec<_>>();

				let options = Parameters.get(1).and_then(|V| {
					if V.is_object() {
						match serde_json::from_value::<
							CommonLibrary::UserInterface::DTO::QuickPick::Struct,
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

				provider
					.ShowQuickPick(items, options)
					.await
					.map(|selected_items| json!(selected_items))
					.map_err(|e| e.to_string())
			})
		},

		"UserInterface.ShowInputBox" => {
			crate::effect!(run_time, {
				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let options =
					match Parameters.get(0) {
						Some(Value::Object(obj)) => match serde_json::from_value::<
							CommonLibrary::UserInterface::DTO::InputBox::Struct,
						>(
							Value::Object(obj.clone()),
						) {
							Ok(dto) => Some(dto),
							Err(e) => {
								dev_log!(
									"ipc",
									"warn: Failed to deserialize \
									 InputBox::Struct: {}",
									e
								);

								Some(CommonLibrary::UserInterface::DTO::InputBox::Struct::default())
							},
						},

						_ => None,
					};

				provider
					.ShowInputBox(options)
					.await
					.map(|input_opt| json!(input_opt))
					.map_err(|e| e.to_string())
			})
		},

		"UserInterface.ShowOpenDialog" => {
			crate::effect!(run_time, {
				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let options = match Parameters.get(0) {
					Some(Value::Object(obj)) => {
						match serde_json::from_value::<
							CommonLibrary::UserInterface::DTO::OpenDialog::Struct,
						>(Value::Object(obj.clone()))

						{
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

				provider
					.ShowOpenDialog(options)
					.await
					.map(|path_buf_opt| json!(path_buf_opt))
					.map_err(|e| e.to_string())
			})
		},

		"UserInterface.ShowSaveDialog" => {
			crate::effect!(run_time, {
				let provider:Arc<dyn Provider::Trait> =
					run_time.Environment.Require();

				let options = match Parameters.get(0) {
					Some(Value::Object(obj)) => {
						match serde_json::from_value::<
							CommonLibrary::UserInterface::DTO::SaveDialog::Struct,
						>(Value::Object(obj.clone()))

						{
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

				provider
					.ShowSaveDialog(options)
					.await
					.map(|path_buf_opt| json!(path_buf_opt))
					.map_err(|e| e.to_string())
			})
		},

		_ => None,
	}
}
