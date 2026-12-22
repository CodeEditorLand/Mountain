//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Storage: storage methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for `Storage.Get`, `Storage.Set`,
//!   `Storage.GetItems` and the MainThread storage methods
//!   `initializeExtensionStorage`, `setValue` and
//!   `registerExtensionStorageKeysToSync`.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a matched method and returns `None`
//!   otherwise.
//! - `Storage.Get` returns the stored value (`null` when absent) and
//!   `Storage.Set` returns `null`; `Storage.GetItems` returns `[[key, value]]`
//!   tuples.
//! - Refuses a method outside those three by returning `None` (mechanism:
//!   `match` in `Matches` and `CreateEffect`).
//! - Refuses a failed bulk read by returning `[]` (mechanism: `match` on
//!   `GetAllStorage` and on the object shape).
//!
//! ## Limits
//!
//! - Does not propagate `GetAllStorage` errors or non-object state;
//!   `Storage.GetItems` reports both as an empty array.
//! - Does not validate keys; a missing key becomes `""`.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is one of the extension-storage methods.
pub fn Matches(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Storage").contains(&MethodName)
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};

use serde_json::{Value, json};

use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{BoolAt, StringAt},
	MappedEffectType::MappedEffect,
};

/// Builds the effect for a storage method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to the storage result or an error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"Storage.Get" => {
			effect!(run_time, {
				let provider:Arc<dyn Storage::Provider::Trait> =
					run_time.Environment.Require();

				let key = StringAt(&Parameters, 0);

				M!(provider
					.GetStorageValue(false, &key)
					.await
					.map(|opt_val| json!(opt_val))
					|> Text)
			})
		},

		"Storage.Set" => {
			effect!(run_time, {
				let provider:Arc<dyn Storage::Provider::Trait> =
					run_time.Environment.Require();

				let key = StringAt(&Parameters, 0);

				let value = Parameters.get(1).cloned();

				M!(provider
					.UpdateStorageValue(false, key, value)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// Bulk-read all key/value pairs as `[[key, value]]` tuples.
		// Cocoon's Memento calls this once at boot to hydrate its cache.
		"Storage.GetItems" => {
			effect!(run_time, {
				let provider:Arc<dyn Storage::Provider::Trait> =
					run_time.Environment.Require();

				match provider.GetAllStorage(true).await {
					Ok(State) => {
						match State.as_object() {
							Some(Obj) => {
								let Tuples:Vec<Value> = Obj
									.iter()
									.map(|(K, V)| {
										let ValStr = match V {
											Value::String(S) => S.clone(),
											_ => V.to_string(),
										};

										json!([K, ValStr])
									})
									.collect();

								Ok(json!(Tuples))
							},

							None => Ok(json!([])),
						}
					},
					Err(_) => Ok(json!([])),
				}
			})
		},

		// MainThreadStorageShape.$initializeExtensionStorage(shared,
		// extensionId): returns the serialized memento state or null.
		"initializeExtensionStorage" => {
			effect!(run_time, {
				let provider:Arc<dyn Storage::Provider::Trait> =
					run_time.Environment.Require();

				let shared = BoolAt(&Parameters, 0);

				match provider.GetAllStorage(shared).await {
					Ok(State) if !State.is_null() => {
						Ok(json!(State.to_string()))
					},

					Ok(_) => Ok(json!(null)),

					Err(Error) => Err(Error.to_string()),
				}
			})
		},

		// MainThreadStorageShape.$setValue(shared, extensionId, value):
		// replaces the whole memento state for the scope.
		"setValue" => {
			effect!(run_time, {
				let provider:Arc<dyn Storage::Provider::Trait> =
					run_time.Environment.Require();

				let shared = BoolAt(&Parameters, 0);

				let value = Parameters.get(2).cloned().unwrap_or(json!({}));

				M!(provider
					.SetAllStorage(shared, value)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadStorageShape.$registerExtensionStorageKeysToSync:
		// acknowledged; there is no sync service in Mountain today.
		"registerExtensionStorageKeysToSync" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		_ => None,
	}
}
