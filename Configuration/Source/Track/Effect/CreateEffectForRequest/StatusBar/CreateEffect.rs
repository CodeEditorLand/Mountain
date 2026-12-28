//! # LibraryMountain::Track::Effect::CreateEffectForRequest::StatusBar::CreateEffect: status-bar effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   handles `$statusBar:set`, `$statusBar:dispose`, `$setStatusBarMessage` and
//!   `$disposeStatusBarMessage`; returns `None` otherwise.
//! - `$statusBar:set` refuses a missing `id` and `$statusBar:dispose`,
//!   `$setStatusBarMessage` and `$disposeStatusBarMessage` refuse a missing or
//!   empty id (mechanism: `Require`/`filter` mapped into `Err(String)`).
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
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"$statusBar:set" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				// The extension host serialises this as an object with named
				// fields, matching the shape used by the RPC
				// layer (EntryIdentifier = id).
				let entry = EntryFromParameters::Fn(&Parameters)?;

				M!(provider
					.SetStatusBarEntry(entry)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$statusBar:dispose" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				// Require a non-empty id so a missing id cannot silently
				// target the wrong entry.
				let id = IDOf::Fn(
					&Parameters,
					&["id", "entryID", "entryId", "handle"],
				);

				if id.is_empty() {
					return Err(
						"$statusBar:dispose: missing or empty entry id"
							.to_string(),
					);
				}

				M!(provider
					.DisposeStatusBarEntry(id)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadStatusBarShape.$setEntry and the canonical
		// `$statusBar:set-entry` / `$statusBar:update` spellings. The
		// positional argument order follows the extension protocol.
		"$statusBar:set-entry"
		| "$statusBar:setEntry"
		| "$statusBar:update" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				let entry = EntryFromParameters::Fn(&Parameters)?;

				M!(provider
					.SetStatusBarEntry(entry)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadStatusBarShape.$disposeEntry and the canonical
		// `$statusBar:dispose-entry` spelling (the legacy `$statusBar:dispose`
		// arm above handles the positional Cocoon shape).
		"$statusBar:dispose-entry" | "$statusBar:disposeEntry" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				let id = IDOf::Fn(
					&Parameters,
					&["id", "entryID", "entryId", "handle"],
				);

				if id.is_empty() {
					return Err(
						"$statusBar:dispose-entry: missing or empty entry \
						 id"
						.to_string(),
					);
				}

				M!(provider
					.DisposeStatusBarEntry(id)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// Temporary status-bar messages from the canonical channel family.
		"$statusBar:set-message" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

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
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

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
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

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
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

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
	fn EntryFromParameters_Reads_Object_And_Positional_Shapes() {
		let Object = EntryFromParameters::Fn(&json!({
			"alignLeft": true,
			"command": "cmd.open",
			"extensionId": "ext",
			"id": "entry-1",
			"priority": 7.0,
			"text": "hello",
		}))
		.expect("object entry");

		assert_eq!(Object.EntryIdentifier, "entry-1");

		assert_eq!(Object.ItemIdentifier, "entry-1");

		assert_eq!(Object.Text, "hello");

		assert_eq!(Object.Priority, Some(7.0));

		let Positional = EntryFromParameters::Fn(&json!([
			"entry-2", "item-2", "ext", "name", "text", null, false, "cmd.run",
			null, null, false, 1.5
		]))
		.expect("positional entry");

		assert_eq!(Positional.EntryIdentifier, "entry-2");

		assert_eq!(Positional.ItemIdentifier, "item-2");

		assert_eq!(Positional.Name.as_deref(), Some("name"));

		assert_eq!(Positional.IsAlignedLeft, false);

		assert!(
			EntryFromParameters::Fn(&json!({ "text": "missing id" })).is_err()
		);
	}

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

	use super::{
		super::Parameters::{EntryFromParameters, IDOf},
		*,
	};
}

use std::sync::Arc;

use Common::{Environment::Requires::Trait as _, StatusBar::Provider::Trait};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::Text::StringAt::Fn as StringAt,
	MappedEffectType::MappedEffect::Type as MappedEffect,
};
use super::Parameters::{EntryFromParameters, IDOf};
