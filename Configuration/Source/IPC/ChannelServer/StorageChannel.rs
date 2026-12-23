//! # LibraryMountain::IPC::ChannelServer::StorageChannel: vanilla `storage` channel adapter
//!
//! ## Contract
//!
//! - `Outcome { Value, Changes }`: the JSON result plus the storage changes
//!   (`(key, Some(value))` for a write, `(key, None)` for a delete) the caller
//!   publishes as `onDidChangeStorage`.
//! - `Call(Transport: &dyn RendererTransport, Command: &str, Arg: &Value) ->
//!   Result<Outcome, String>`: implements the vanilla `StorageDatabaseChannel`
//!   commands over Mountain's `Storage::Provider::Trait`; the transport
//!   supplies the Tauri handle that owns the managed runtime:
//!   - `getValue` `{ key }` -> stored value or `null`;
//!   - `getItems` -> `[[key, value], ...]` tuples of the scope;
//!   - `updateItems` `{ insert?: [[key, value], ...], delete?: [key, ...] }` ->
//!     writes/deletes each entry, returns `null`;
//!   - `compareAndSwap` `{ key, expectedValue, newValue }` -> `{ swapped,
//!     currentValue }`;
//!   - `optimize` -> delegates to `dispatch_renderer_method(Transport,
//!     "storage:optimize", [], None)`;
//!   - `isUsed` -> `false` (Mountain keeps JSON mementos, no sqlite path);
//!   - `getFallbackApplicationStorageItems` -> `[]`.
//! - Scope: a non-null `Arg.workspace` selects workspace storage (`IsGlobal =
//!   false`); every other scope (application, profile, applicationShared) maps
//!   to global storage (`IsGlobal = true`), matching Mountain's two-scope
//!   provider model.
//! - Refuses an unknown command with `Method not found: storage.<command>`, a
//!   missing/non-string `key` with an explicit message, and provider failures
//!   with `Context("...")` error text (mechanism: `Result`).
//! - `MUST` return `null` for a missing key (vanilla `getValue` contract).
//!
//! ## Limits
//!
//! - `profile` and `applicationShared` scopes collapse to global storage.
//! - `onDidChangeStorage` is published only for writes made through this
//!   channel's `updateItems` (the `sky://storage/changed` path is not bridged
//!   here).
//! - `isUsed` is always `false`; `optimize` flushes through the storage router.

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::Manager;

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Transport::RendererAdapter::{RendererTransport, dispatch_renderer_method},
};

/// Result of one storage channel call: the JSON reply plus the change list
/// for `onDidChangeStorage` publication.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
	/// Reply value returned to the caller.
	pub Value:Value,

	/// Storage changes: `(key, Some(value))` written, `(key, None)` deleted.
	pub Changes:Vec<(String, Option<Value>)>,
}

/// Whether the request addresses workspace storage (`workspace` non-null).
fn Is_Workspace(Arg:&Value) -> bool {
	!Arg.get("workspace").is_none_or(Value::is_null)
}

/// Provider scope flag for `Arg` (`true` = global, `false` = workspace).
fn Global_Scope(Arg:&Value) -> bool { !Is_Workspace(Arg) }

/// Resolves the storage provider from the managed runtime.
fn Provider_Of(
	Transport:&dyn RendererTransport,
) -> Result<std::sync::Arc<dyn Storage::Provider::Trait>, String> {
	let ApplicationHandle =
		Transport.Application_Handle().ok_or_else(|| {
			"ApplicationRunTime not found in app state".to_string()
		})?;

	let RunTime:std::sync::Arc<ApplicationRunTime> = ApplicationHandle
		.try_state::<std::sync::Arc<ApplicationRunTime>>()
		.ok_or_else(|| "ApplicationRunTime not found in app state".to_string())?
		.inner()
		.clone();

	Ok(RunTime.Environment.Require())
}

/// Extracts the required string `key` from `Arg`.
fn Key_Of(Arg:&Value) -> Result<String, String> {
	Arg.get("key")
		.ok_or_else(|| "Missing storage key".to_string())?
		.as_str()
		.map(str::to_string)
		.ok_or_else(|| "Storage key must be a string".to_string())
}

/// Dispatches one vanilla `storage` channel command.
///
/// # Errors
///
/// Returns a string error for an unknown command, a malformed request or a
/// provider failure.
pub async fn Call(
	Transport:&dyn RendererTransport,

	Command:&str,

	Arg:&Value,
) -> Result<Outcome, String> {
	match Command {
		"getValue" => {
			let Key = Key_Of(Arg)?;

			let Provider = Provider_Of(Transport)?;

			let Stored = Provider
				.GetStorageValue(Global_Scope(Arg), &Key)
				.await
				.map_err(|Error| {
					format!("Failed to get storage item: {Error}")
				})?;

			Ok(Outcome {
				Value:Stored.unwrap_or(Value::Null),
				Changes:Vec::new(),
			})
		},

		"getItems" => {
			let Provider = Provider_Of(Transport)?;

			let State =
				Provider.GetAllStorage(Global_Scope(Arg)).await.map_err(
					|Error| format!("Failed to read storage items: {Error}"),
				)?;

			let Tuples:Vec<Value> = State
				.as_object()
				.map(|Object| {
					Object
						.iter()
						.map(|(Key, Value)| json!([Key, Value]))
						.collect()
				})
				.unwrap_or_default();

			Ok(Outcome { Value:json!(Tuples), Changes:Vec::new() })
		},

		"updateItems" => {
			let Provider = Provider_Of(Transport)?;

			let Is_Global = Global_Scope(Arg);

			let mut Changes:Vec<(String, Option<Value>)> = Vec::new();

			if let Some(Insert) = Arg.get("insert").and_then(Value::as_array) {
				for Entry in Insert {
					let Pair = Entry
						.as_array()
						.filter(|Items| Items.len() == 2)
						.ok_or_else(|| {
							"storage.updateItems insert entry must be [key, value]"
								.to_string()
						})?;

					let Key = Pair[0]
						.as_str()
						.ok_or_else(|| {
							"storage.updateItems insert key must be a string"
								.to_string()
						})?
						.to_string();

					let Value = Pair[1].clone();

					Provider
						.UpdateStorageValue(
							Is_Global,
							Key.clone(),
							Some(Value.clone()),
						)
						.await
						.map_err(|Error| {
							format!("Failed to set storage item: {Error}")
						})?;

					Changes.push((Key, Some(Value)));
				}
			}

			if let Some(Delete) = Arg.get("delete").and_then(Value::as_array) {
				for Entry in Delete {
					let Key = Entry
						.as_str()
						.ok_or_else(|| {
							"storage.updateItems delete key must be a string"
								.to_string()
						})?
						.to_string();

					Provider
						.UpdateStorageValue(Is_Global, Key.clone(), None)
						.await
						.map_err(|Error| {
							format!("Failed to delete storage item: {Error}")
						})?;

					Changes.push((Key, None));
				}
			}

			Ok(Outcome { Value:Value::Null, Changes })
		},

		"compareAndSwap" => {
			let Key = Key_Of(Arg)?;

			let Provider = Provider_Of(Transport)?;

			let Is_Global = Global_Scope(Arg);

			let Current = Provider
				.GetStorageValue(Is_Global, &Key)
				.await
				.map_err(|Error| {
					format!("Failed to get storage item: {Error}")
				})?
				.unwrap_or(Value::Null);

			if Current
				!= Arg.get("expectedValue").cloned().unwrap_or(Value::Null)
			{
				return Ok(Outcome {
					Value:json!({ "currentValue": Current, "swapped": false }),

					Changes:Vec::new(),
				});
			}

			let New_Value = Arg.get("newValue").cloned().unwrap_or(Value::Null);

			Provider
				.UpdateStorageValue(
					Is_Global,
					Key.clone(),
					match New_Value.clone() {
						Value::Null => None,

						Other => Some(Other),
					},
				)
				.await
				.map_err(|Error| {
					format!("Failed to set storage item: {Error}")
				})?;

			let Changes = match New_Value.clone() {
				Value::Null => vec![(Key, None)],

				Other => vec![(Key, Some(Other))],
			};

			Ok(Outcome {
				Value:json!({ "currentValue": New_Value, "swapped": true }),

				Changes,
			})
		},

		"optimize" => {
			dispatch_renderer_method(
				Transport,
				Store::Vocabulary::IPC::Storage_Optimize.to_string(),
				Value::Array(Vec::new()),
				None,
			)
			.await?;

			Ok(Outcome { Value:Value::Null, Changes:Vec::new() })
		},

		"isUsed" => Ok(Outcome { Value:json!(false), Changes:Vec::new() }),

		"getFallbackApplicationStorageItems" => {
			Ok(Outcome { Value:json!([]), Changes:Vec::new() })
		},

		Other => Err(format!("Method not found: storage.{Other}")),
	}
}
