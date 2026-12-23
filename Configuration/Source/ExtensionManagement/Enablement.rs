//! # LibraryMountain::ExtensionManagement::Enablement: which extensions are turned off
//!
//! ## Contract
//!
//! - `Disabled(<Environment>) -> Vec<String>`: reads the global and workspace
//!   memento at the generated `DisabledExtensionsStoragePath` key and returns
//!   lowercased, sorted, deduplicated ids. Workspace-level overrides stored at
//!   `EnabledExtensionsStoragePath` (global and workspace) are subtracted, so
//!   an extension disabled globally but re-enabled in the workspace is not
//!   reported disabled.
//! - `IsDisabled(<Environment>, <ID>) -> bool`: case-insensitive membership in
//!   `Disabled`.
//! - `Parse(<Value>) -> Vec<String>`: parses a JSON string, array of `{id}` or
//!   array of strings into lowercased, sorted, deduplicated ids.
//! - `SetDisabled(<Environment>, <IDs>)`: normalises the ids (lowercase,
//!   sorted, deduplicated) and writes `[{id}]` JSON under the storage key to
//!   the global memento and the storage provider.
//! - `SetDisabledScoped(<Environment>, <IDs>, <Workspace>)`: the same write for
//!   either the global scope (`Workspace = false`) or the workspace memento
//!   and workspace storage provider (`Workspace = true`).
//! - `SetEnabledScoped(<Environment>, <IDs>, <Workspace>)`: the same write for
//!   the generated `EnabledExtensionsStoragePath` key, used by the workspace
//!   `extensionsIdentifiers/enabled` override list. Callers that change the
//!   effective disabled set call `Sync` afterwards.
//! - `Remember(<Environment>)`: records the current disabled set as the host's
//!   last-applied state.
//! - `Sync(<Environment>)`: diffs the current set against the recorded set and
//!   sends `$deltaExtensions` for newly disabled and re-enabled scanned
//!   extensions.
//! - Refuses a malformed stored list by treating it as empty (mechanism:
//!   `collect` ignores parse errors), and skips an id not in
//!   `ScannedExtensions` instead of sending an empty object (mechanism: `match`
//!   on `Option`).
//!
//! ## Limits
//!
//! - `SetDisabled` logs storage-provider errors and does not call `Sync`; the
//!   `extensions:setDisabled` router calls `Sync` after the write.
//! - `SetEnabledScoped` has the same storage-provider error policy; the
//!   `extensions:setEnabled` router calls `Sync` after the write.
//! - `Sync` records the current set and returns without sending when no prior
//!   `Remember` has run.
//! - `Applied` is a process-wide static and tracks only one environment state.
//!
//! Because: Mountain serves the extension list to both the workbench and
//! Cocoon, so it must honour the same disabled list or Cocoon keeps activating
//! disabled extensions.

use std::sync::Mutex;

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Persisted extension metadata (`pinned`, `preRelease`, `targetPlatform`, ...).
pub mod Metadata;

/// The disabled set the extension host was last given.
static Applied:Mutex<Option<Vec<String>>> = Mutex::new(None);

/// The identifiers currently disabled, lowercased and sorted.
pub fn Disabled(Environment:&MountainEnvironment) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Value in [
		Environment.ApplicationState.Configuration.GetGlobalMementoValue(
			crate::Constants::DisabledExtensionsStoragePath,
		),
		Environment.ApplicationState.Configuration.GetWorkSpaceMementoValue(
			crate::Constants::DisabledExtensionsStoragePath,
		),
	] {
		match Value {
			Some(Each) => collect(&Each, &mut Out),

			None => {},
		}
	}

	// A workspace (or the global scope) can re-enable an extension that is
	// disabled (`extensionsIdentifiers/enabled`). The effective disabled set
	// Cocoon must honour subtracts those overrides.
	let mut Enabled:Vec<String> = Vec::new();

	for Value in [
		Environment
			.ApplicationState
			.Configuration
			.GetGlobalMementoValue(crate::Constants::EnabledExtensionsStoragePath),
		Environment
			.ApplicationState
			.Configuration
			.GetWorkSpaceMementoValue(
				crate::Constants::EnabledExtensionsStoragePath,
			),
	] {
		match Value {
			Some(Each) => collect(&Each, &mut Enabled),

			None => {},
		}
	}

	if !Enabled.is_empty() {
		Out.retain(|ID| !Enabled.iter().any(|Each| Each == ID));
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Whether one extension identifier is disabled.
pub fn IsDisabled(Environment:&MountainEnvironment, ID:&str) -> bool {
	let Lower = ID.to_lowercase();

	Disabled(Environment).iter().any(|Each| Each == &Lower)
}

/// Parse a wire value (JSON string or array of `{id}` / strings) into ids.
pub fn Parse(Value:&Value) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	collect(Value, &mut Out);

	Out.sort();

	Out.dedup();

	Out
}

/// Persist the disabled list under the storage key and update the global
/// memento and storage provider.
pub async fn SetDisabled(Environment:&MountainEnvironment, IDs:&[String]) {
	SetDisabledScoped(Environment, IDs, false).await;
}

/// Persist the disabled list for one scope: `Workspace = false` writes the
/// global memento and global storage provider; `Workspace = true` writes the
/// workspace memento and workspace storage provider.
pub async fn SetDisabledScoped(
	Environment:&MountainEnvironment,
	IDs:&[String],
	Workspace:bool,
) {
	SetScoped(
		Environment,
		crate::Constants::DisabledExtensionsStoragePath,
		IDs,
		Workspace,
	)
	.await;
}

/// Persist the enabled override list for one scope: `Workspace = false` writes
/// the global memento and global storage provider; `Workspace = true` writes
/// the workspace memento and workspace storage provider.
pub async fn SetEnabledScoped(
	Environment:&MountainEnvironment,
	IDs:&[String],
	Workspace:bool,
) {
	SetScoped(
		Environment,
		crate::Constants::EnabledExtensionsStoragePath,
		IDs,
		Workspace,
	)
	.await;
}

/// Shared writer for the disabled/enabled lists under one storage key.
async fn SetScoped(
	Environment:&MountainEnvironment,
	Key:&str,
	IDs:&[String],
	Workspace:bool,
) {
	let mut Normalized:Vec<String> =
		IDs.iter().map(|ID| ID.to_lowercase()).collect();

	Normalized.sort();

	Normalized.dedup();

	let Serialized = json!(Normalized
		.iter()
		.map(|ID| json!({ "id": ID }))
		.collect::<Vec<_>>());

	let Text =
		serde_json::to_string(&Serialized).unwrap_or_else(|_| "[]".to_string());

	match Workspace {
		true => {
			Environment
				.ApplicationState
				.Configuration
				.SetWorkSpaceMementoValue(
					Key.to_string(),
					Value::String(Text.clone()),
				);
		},

		false => {
			Environment
				.ApplicationState
				.Configuration
				.SetGlobalMementoValue(
					Key.to_string(),
					Value::String(Text.clone()),
				);
		},
	}

	let Provider:std::sync::Arc<dyn Storage::Provider::Trait> =
		Environment.Require();

	if let Err(Error) = Provider
		.UpdateStorageValue(
			!Workspace,
			Key.to_string(),
			Some(Value::String(Text)),
		)
		.await
	{
		dev_log!(
			"extensions",
			"warn: [Enablement] failed to persist {} (workspace={}): {}",
			Key,
			Workspace,
			Error
		);
	}
}

/// Record the disabled set the boot path already applied to Cocoon's init
/// payload, so the first runtime change diffs against the real state.
pub fn Remember(Environment:&MountainEnvironment) {
	let Current = Disabled(Environment);

	match Applied.lock() {
		Ok(mut Guard) => {
			*Guard = Some(Current);
		},

		Err(_) => {},
	}
}

/// Diff the current disabled set against what the extension host holds and
/// send the matching `$deltaExtensions`.
pub fn Sync(Environment:&MountainEnvironment) {
	let New = Disabled(Environment);

	let Old = match Applied.lock() {
		Ok(Guard) => Guard.clone(),

		Err(_) => None,
	};

	let Old = M!(Let_Some(Old, Old, {
		Remember(Environment);

		return;
	}));

	if Old == New {
		return;
	}

	let mut ToRemove:Vec<Value> = Vec::new();

	let mut ToAdd:Vec<Value> = Vec::new();

	for ID in &New {
		if !Old.contains(ID) {
			match Extension_Value(Environment, ID) {
				Some(Each) => ToRemove.push(Each),

				None => {},
			}
		}
	}

	for ID in &Old {
		if !New.contains(ID) {
			match Extension_Value(Environment, ID) {
				Some(Each) => ToAdd.push(Each),

				None => {},
			}
		}
	}

	match ToAdd.is_empty() && ToRemove.is_empty() {
		true => {},

		false => {
			crate::IPC::WindServiceHandlers::Extension::NotifyCocoonDeltaExtensions::Fn(
				ToAdd,
				ToRemove,
				Environment.KnownLanguageIds(),
			);
		},
	}

	match Applied.lock() {
		Ok(mut Guard) => {
			*Guard = Some(New);
		},

		Err(_) => {},
	}
}

/// The serialized descriptor for one scanned extension, matched
/// case-insensitively.
fn Extension_Value(Environment:&MountainEnvironment, ID:&str) -> Option<Value> {
	let Collection = &Environment.ApplicationState.Extension.ScannedExtensions;

	(match Collection.Get(ID) {
		Some(Each) => Some(Each),

		None => {
			Collection
				.GetAll()
				.into_iter()
				.find(|(Key, _)| Key.eq_ignore_ascii_case(ID))
				.map(|(_, Each)| Each)
		},
	})
	.and_then(|Each| serde_json::to_value(Each).ok())
}

/// Read ids from a JSON string, array of `{id}` or array of strings.
fn collect(Value:&Value, Out:&mut Vec<String>) {
	match Value {
		Value::String(Text) => {
			match serde_json::from_str::<Value>(Text) {
				Ok(Parsed) => collect(&Parsed, Out),

				Err(_) => {},
			}
		},

		Value::Array(Items) => {
			for Item in Items {
				match Item.get("id").and_then(|Each| Each.as_str()) {
					Some(ID) => Out.push(ID.to_lowercase()),

					None => {
						match Item.as_str() {
							Some(ID) => Out.push(ID.to_lowercase()),

							None => {},
						}
					},
				}
			}
		},

		_ => {},
	}
}

/// Proves the wire parser accepts the storage string and both array shapes and
/// returns lowercased, sorted, deduplicated ids.
#[cfg(test)]
mod Test {
	use super::*;
	use serde_json::json;

	/// The stored JSON string and an array of `{id}`/strings parse to one
	/// canonical list.
	#[test]
	fn parses_wire_shapes() {
		assert_eq!(
			Parse(&json!(r#"[{"id":"A.B"},{"id":"c.d"}]"#)),
			vec!["a.b".to_string(), "c.d".to_string()]
		);

		assert_eq!(
			Parse(&json!([{ "id": "X.Y" }, "z.w"])),
			vec!["x.y".to_string(), "z.w".to_string()]
		);
	}
}
