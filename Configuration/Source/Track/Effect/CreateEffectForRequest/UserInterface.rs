//! # LibraryMountain::Track::Effect::CreateEffectForRequest::UserInterface: UI methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for the `UserInterface.` prefix.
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
use tauri::Runtime;

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{StringAt, StringAtOr},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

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

		"UserInterface.ShowQuickPick" => {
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

		"UserInterface.ShowInputBox" => {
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

		"UserInterface.ShowOpenDialog" => {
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

		"UserInterface.ShowSaveDialog" => {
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

		_ => None,
	}
}
