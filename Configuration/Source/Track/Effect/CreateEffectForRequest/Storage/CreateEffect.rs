//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Storage::CreateEffect: storage effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for a matched method and returns `None` otherwise.
//! - `Storage.Get` returns the stored value (`null` when absent) and
//!   `Storage.Set` returns `null`; `Storage.GetItems` returns `[[key, value]]`
//!   tuples.
//! - `registerExtensionStorageKeysToSync(shared, extensionId, keys)` records
//!   the extension's sync key set through
//!   `Storage::Provider::Trait::RegisterStorageKeysToSync` and returns `null`;
//!   a provider refusal is returned as an error string.
//! - `initializeExtensionStorage(shared, extensionId)` reads only that
//!   extension's stored Memento JSON text (or `null` when absent) and registers
//!   the extension id as watched for shared-storage notifications.
//! - `setValue(shared, extensionId, value)` stores the serialized Memento JSON
//!   text under the extension id without replacing other scope entries. A
//!   global write notifies `ExtHostStorage$acceptValue` once through the
//!   storage-change path; a failed write is returned as an error.
//! - Refuses a method outside those handlers by returning `None` (mechanism:
//!   `match` in `Matches::Fn` and `CreateEffect::Fn`).
//! - Refuses a failed bulk read by returning `[]` (mechanism: `match` on
//!   `GetAllStorage` and on the object shape).
//!
//! ## Limits
//!
//! - Does not propagate `GetAllStorage` errors or non-object state;
//!   `Storage.GetItems` reports both as an empty array.
//! - Does not validate keys; a missing key becomes `""`.
//! - Records sync keys locally only: Mountain has no Air transport for the sync
//!   payload, so nothing pushes or pulls the registered keys.

/// Builds the effect for a storage method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to the storage result or an error string.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"Storage.Get" => {
			effect!(run_time, {
				let provider: Arc<dyn Storage::Provider::StorageProviderTrait> =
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
				let provider: Arc<dyn Storage::Provider::StorageProviderTrait> =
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
				let provider: Arc<dyn Storage::Provider::StorageProviderTrait> =
					run_time.Environment.Require();

				match provider.GetAllStorage(true).await {
					Ok(State) => {
						match State.as_object() {
							Some(Obj) => {
								let Tuples: Vec<Value> = Obj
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
					Err(Error) => {
						dev_log!(
							"storage",
							"warn: [Storage] Storage.GetItems failed: {:?}",
							Error
						);

						Ok(json!([]))
					},
				}
			})
		},

		// MainThreadStorageShape.$initializeExtensionStorage(shared,
		// extensionId): returns only the extension's serialized memento state
		// or null, and records the extension id as a shared-storage watcher.
		"initializeExtensionStorage" => {
			effect!(run_time, {
				let provider: Arc<dyn Storage::Provider::StorageProviderTrait> =
					run_time.Environment.Require();

				let shared = BoolAt(&Parameters, 0);

				let extension_id = Parameters
					.get("extensionId")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| StringAt(&Parameters, 1));

				if shared && !extension_id.is_empty() {
					WatchExtensionStorage::Watch(
						WatchExtensionStorage::DefaultSideCarIdentifier,
						&extension_id,
					);
				}

				match provider.GetStorageValue(shared, &extension_id).await {
					Ok(Some(Value::String(Text))) => Ok(json!(Text)),

					Ok(Some(Other)) => Ok(json!(Other.to_string())),

					Ok(None) => {
						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:Storage",
							),
						)
					},

					Err(Error) => Err(Error.to_string()),
				}
			})
		},

		// MainThreadStorageShape.$setValue(shared, extensionId, value):
		// stores only that extension's serialized memento map under its id,
		// preserving every other storage entry. The global storage-change path
		// emits the single `ExtHostStorage$acceptValue` notification for
		// watched keys.
		"setValue" => {
			effect!(run_time, {
				let provider: Arc<dyn Storage::Provider::StorageProviderTrait> =
					run_time.Environment.Require();

				let shared = BoolAt(&Parameters, 0);

				let extension_id = Parameters
					.get("extensionId")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| StringAt(&Parameters, 1));

				let value = Parameters.get(2).cloned().unwrap_or(json!({}));

				let RawState = match &value {
					Value::String(Text) => Text.clone(),

					_ => value.to_string(),
				};

				if shared && !extension_id.is_empty() {
					WatchExtensionStorage::Watch(
						WatchExtensionStorage::DefaultSideCarIdentifier,
						&extension_id,
					);
				}

				M!(provider
					.UpdateStorageValue(
						shared,

						extension_id,

						Some(Value::String(RawState)),
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadStorageShape.$registerExtensionStorageKeysToSync(shared,
		// extensionId, keys): records the extension's sync key set. Mountain
		// has no Air transport for the payload itself, so this is local sync
		// state that `GetStorageSyncPayload` can export.
		"registerExtensionStorageKeysToSync" => {
			effect!(run_time, {
				let provider: Arc<dyn Storage::Provider::StorageProviderTrait> =
					run_time.Environment.Require();

				let shared = BoolAt(&Parameters, 0);

				let extension_id = Parameters
					.get("extensionId")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| StringAt(&Parameters, 1));

				let keys = Parameters
					.get("keys")
					.or_else(|| Parameters.get(2))
					.and_then(Value::as_array)
					.map(|Items| {
						Items
							.iter()
							.filter_map(Value::as_str)
							.map(str::to_string)
							.collect::<Vec<String>>()
					})
					.unwrap_or_default();

				M!(provider
					.RegisterStorageKeysToSync(shared, extension_id, keys)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	Environment::Transport::StorageProvider::WatchExtensionStorage,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			Flag::BoolAt::Fn as BoolAt,
			Text::StringAt::Fn as StringAt,
		},
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
	dev_log,
};
