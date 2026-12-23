//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Secrets: secret methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for `secrets.get`, `secrets.store`,
//!   `secrets.delete` and the MainThread secret-state methods `getPassword`,
//!   `setPassword`, `deletePassword` and `getKeys`.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a matched method and returns `None`
//!   otherwise.
//! - `secrets.get` returns the stored value or `null` when absent;
//!   `secrets.store` and `secrets.delete` return `null`.
//! - `getKeys` calls `Secret::Provider::Trait::GetSecretKeys` and returns the
//!   session key list for the extension (`[]` when no key was written in this
//!   process); a provider failure resolves to `Err(String)`.
//! - `secrets.store`/`setPassword` and `secrets.delete`/`deletePassword`
//!   delegate to `Secret::Provider::Trait::StoreSecret`/`DeleteSecret`, which
//!   send `$onDidChangePassword({ extensionId, key })` to `cocoon-main` so the
//!   ext host fires `context.secrets.onDidChange({ key })`; the effect replies
//!   stay `null`.
//! - Refuses a method outside those three by returning `None` (mechanism:
//!   `match` in `Matches` and `CreateEffect`).
//! - Refuses a provider error by resolving the effect to `Err(String)`
//!   (mechanism: `Result` mapped through `match`/`Text`).
//!
//! ## Limits
//!
//! - Does not validate the key or extension identifier; missing fields fall
//!   back to `""` and `"unknown"` respectively.
//! - Does not distinguish a missing extension identifier from the literal
//!   `"unknown"`.
//! - The change notification is fire-and-forget and uses the `"unknown"`
//!   extension fallback for payloads that omit the identifier, so an omitted
//!   identifier never matches a real extension listener in the ext host.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.
//! Implementation detail: `ExtractSecretKey` is a private helper used only by
//! `CreateEffect`.

/// Returns whether `MethodName` is one of the secret-storage methods.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Secrets").contains(&MethodName)
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Secret,
	Secret::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{StringAt, StringAtOr},
	MappedEffectType::MappedEffect,
};

/// Extracts `(Key, ExtensionIdentifier)` from an object (`key`,
/// `extension_id` or `extensionId`) or from positional parameters (index 0
/// key, index 2 extension identifier).
///
/// Missing fields fall back to `""` and `"unknown"`.
fn ExtractSecretKey(Parameters:&Value) -> (String, String) {
	match Parameters.as_object() {
		Some(Object) => {
			let Key = M!(Object |> Key("key") |> Texted |> Or("") |> Genic);

			let ExtensionID = M!(Object |> Key("extension_id") |> Texted)
				.or_else(|| M!(Object |> Key("extensionId") |> Texted))
				.unwrap_or("unknown")
				.to_string();

			(Key, ExtensionID)
		},

		None => {
			let Key = StringAt(Parameters, 0);

			(Key, StringAtOr(Parameters, 2, "unknown"))
		},
	}
}

/// Builds the effect for a secret-storage method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to the provider result or its error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"secrets.get" => {
			effect!(run_time, {
				let provider:Arc<dyn Secret::Provider::Trait> =
					run_time.Environment.Require();

				let (Key, ExtensionID) = ExtractSecretKey(&Parameters);

				match provider.GetSecret(ExtensionID, Key).await {
					Ok(Some(Value)) => Ok(json!(Value)),
					Ok(None) => {
						Store::Discard::Ack(Store::Discard::Reason::New(
							"Effect:Secrets",
						))
					},
					Err(Error) => Err(Error.to_string()),
				}
			})
		},

		"secrets.store" => {
			effect!(run_time, {
				let provider:Arc<dyn Secret::Provider::Trait> =
					run_time.Environment.Require();

				let (Key, ExtensionID) = ExtractSecretKey(&Parameters);

				let SecretValue = match Parameters.as_object() {
					Some(Object) => {
						M!(Object |> Key("value") |> Texted |> Or("") |> Genic)
					},

					None => StringAt(&Parameters, 1),
				};

				M!(provider
					.StoreSecret(ExtensionID, Key, SecretValue)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"secrets.delete" => {
			effect!(run_time, {
				let provider:Arc<dyn Secret::Provider::Trait> =
					run_time.Environment.Require();

				let (Key, ExtensionID) = ExtractSecretKey(&Parameters);

				M!(provider
					.DeleteSecret(ExtensionID, Key)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadSecretStateShape.$getPassword(extensionId, key).
		"getPassword" => {
			effect!(run_time, {
				let provider:Arc<dyn Secret::Provider::Trait> =
					run_time.Environment.Require();

				let ExtensionID = StringAt(&Parameters, 0);

				let Key = StringAt(&Parameters, 1);

				match provider.GetSecret(ExtensionID, Key).await {
					Ok(Some(Value)) => Ok(json!(Value)),
					Ok(None) => {
						Store::Discard::Ack(Store::Discard::Reason::New(
							"Effect:Secrets",
						))
					},
					Err(Error) => Err(Error.to_string()),
				}
			})
		},

		// MainThreadSecretStateShape.$setPassword(extensionId, key, value).
		"setPassword" => {
			effect!(run_time, {
				let provider:Arc<dyn Secret::Provider::Trait> =
					run_time.Environment.Require();

				let ExtensionID = StringAt(&Parameters, 0);

				let Key = StringAt(&Parameters, 1);

				let SecretValue = StringAt(&Parameters, 2);

				M!(provider
					.StoreSecret(ExtensionID, Key, SecretValue)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadSecretStateShape.$deletePassword(extensionId, key).
		"deletePassword" => {
			effect!(run_time, {
				let provider:Arc<dyn Secret::Provider::Trait> =
					run_time.Environment.Require();

				let ExtensionID = StringAt(&Parameters, 0);

				let Key = StringAt(&Parameters, 1);

				M!(provider
					.DeleteSecret(ExtensionID, Key)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadSecretStateShape.$getKeys(extensionId). The OS keyring has
		// no enumeration operation, so the provider answers from the session
		// key registry it records on every StoreSecret.
		"getKeys" => {
			effect!(run_time, {
				let provider:Arc<dyn Secret::Provider::Trait> =
					run_time.Environment.Require();

				let ExtensionID = StringAt(&Parameters, 0);

				M!(provider
					.GetSecretKeys(ExtensionID)
					.await
					.map(|Keys| json!(Keys))
					|> Text)
			})
		},

		_ => None,
	}
}
