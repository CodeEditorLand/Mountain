//! # LibraryMountain::Track::Effect::CreateEffectForRequest::StatusBar::CreateEffect: status-bar effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   handles the temporary status-bar messages `$statusBar:set-message`,
//!   `$statusBar:dispose-message`, `$setStatusBarMessage` and
//!   `$disposeStatusBarMessage`; returns `None` otherwise.
//! - Status-bar entries (`$statusBar:set`, `$statusBar:dispose`, the
//!   `$statusBar:set-entry`/`$statusBar:update` and `$statusBar:dispose-entry`
//!   aliases) are owned by the stock renderer `MainThreadStatusBar` and are
//!   deliberately not handled here.
//! - The message arms refuse a missing or empty id (mechanism:
//!   `Require`/`filter` mapped into `Err(String)`).
//! - `MUST` treat disposal as an explicit request: `$disposeStatusBarMessage`
//!   is a separate matched method, not inferred from the next message.
//!
//! ## Limits
//!
//! - Does not claim `setStatusBarText`: the ext host sends it as the
//!   `GenericNotification` notification, which the notification dispatcher
//!   forwards to `SkyEmit::SetStatusBarText`; there is no duplicate effect arm.
//! - Does not validate `text` or optional fields; missing values become empty
//!   strings, `false` or `None`.

/// Builds the effect for a status-bar method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to `null` or an error string.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		// Temporary status-bar messages from the canonical channel family.
		"$statusBar:set-message" => {
			effect!(run_time, {
				let provider: Arc<dyn StatusBarProviderTrait> =
					run_time.Environment.Require();

				let id = IDOf::Fn(&Parameters, &["id", "messageID"]);

				let text = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("text")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => StringAt(&Parameters, 1),
				};

				if id.is_empty() {
					return Err(
						"$statusBar:set-message: missing or empty message \
						 id"
						.to_string(),
					);
				}

				M!(provider
					.SetStatusBarMessage(id, text)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$statusBar:dispose-message" => {
			effect!(run_time, {
				let provider: Arc<dyn StatusBarProviderTrait> =
					run_time.Environment.Require();

				let id = IDOf::Fn(&Parameters, &["id", "messageID"]);

				if id.is_empty() {
					return Err(
						"$statusBar:dispose-message: missing or empty \
						 message id"
							.to_string(),
					);
				}

				M!(provider
					.DisposeStatusBarMessage(id)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$setStatusBarMessage" => {
			effect!(run_time, {
				let provider: Arc<dyn StatusBarProviderTrait> =
					run_time.Environment.Require();

				let message_id = Parameters
					.get(0)
					.and_then(Value::as_str)
					.filter(|s| !s.is_empty())
					.ok_or_else(|| {
						"$setStatusBarMessage: missing or empty message id"
							.to_string()
					})?;

				let text = StringAt(&Parameters, 1);

				M!(provider
					.SetStatusBarMessage(message_id.to_string(), text)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$disposeStatusBarMessage" => {
			effect!(run_time, {
				let provider: Arc<dyn StatusBarProviderTrait> =
					run_time.Environment.Require();

				let message_id = Parameters
					.get(0)
					.and_then(Value::as_str)
					.filter(|s| !s.is_empty())
					.ok_or_else(|| {
						"$disposeStatusBarMessage: missing or empty message id"
							.to_string()
					})?;

				M!(provider
					.DisposeStatusBarMessage(message_id.to_string())
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn IDOf_Reads_Named_Aliases_And_Positional() {
		assert_eq!(
			IDOf::Fn(&json!({ "messageID": "m-1" }), &["id", "messageID"]),
			"m-1"
		);

		assert_eq!(IDOf::Fn(&json!(["p-1"]), &["id"]), "p-1");

		assert_eq!(IDOf::Fn(&json!("bare"), &["id"]), "bare");

		assert!(IDOf::Fn(&json!({}), &["id"]).is_empty());
	}

	use serde_json::json;

	use super::{super::Parameters::IDOf, *};
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	StatusBar::Provider::StatusBarProviderTrait,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::Text::StringAt::Fn as StringAt,
	MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
};
use super::Parameters::IDOf;
