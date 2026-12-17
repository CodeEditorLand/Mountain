//! # CreateEffectForRequest::Secrets: the secret-storage methods
//!
//! ## What this is
//!
//! Answers for `secrets.get`, `secrets.store` and `secrets.delete` - the
//! lowercase extension-facing spellings, building the effect that carries out
//! each one. `Matches` decides whether a method belongs here; `CreateEffect`
//! returns `None` when it does not and the built effect when it does.
//!
//! ## What it refuses
//!
//! - A method outside that list: `Matches` compares against literal names, so
//!   no neighbouring RPC method is silently absorbed by this module.

/// matches.
pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"secrets.get" | "secrets.store" | "secrets.delete" => true,

		_ => false,
	}
}

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Secret,
	Secret::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{string_at, string_at_or},
	MappedEffectType::MappedEffect,
};

/// Helper: Accept either positional `[key, value?]` or an object
/// `{ key, extension_id?, extensionID? }`, returning `(Key,
/// ExtensionIdentifier)`.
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
			let Key = string_at(Parameters, 0);

			let ExtensionID = string_at_or(Parameters, 2, "unknown");

			(Key, ExtensionID)
		},
	}
}

/// Creates effect.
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
					Ok(None) => Ok(Value::Null),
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

					None => string_at(&Parameters, 1),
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

		_ => None,
	}
}
