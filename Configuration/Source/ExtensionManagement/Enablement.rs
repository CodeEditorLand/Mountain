//! # Mountain::ExtensionManagement::Enablement: which extensions are turned off
//!
//! ## What this is
//!
//! Reads and writes the user's disabled-extension list under VS Code's own
//! storage key (`extensionsIdentifiers/disabled`), and keeps the extension
//! host in step: a newly disabled extension is removed from Cocoon with
//! `$deltaExtensions`, a newly enabled one is added back.
//!
//! ## Why it exists
//!
//! The workbench keeps its enablement state in its own storage. Mountain
//! serves the extension list to both the workbench and Cocoon, so unless it
//! honours the same list, a Disable click only hides the extension in the
//! view while Cocoon keeps activating it. The workbench bridge forwards every
//! change to `extensions:setDisabled`; the boot path reads the same key, so a
//! disabled extension stays off across restarts.
//!
//! ## What it refuses
//!
//! - A malformed stored list: treated as empty, never as a parse failure that
//!   stops boot.
//! - A delta for an extension that is not scanned: skipped rather than sent as
//!   an empty object.

use std::sync::Mutex;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// The storage key VS Code's extension enablement services write.
pub const DisabledKey:&str = "extensionsIdentifiers/disabled";

/// The disabled set the extension host was last given.
static Applied:Mutex<Option<Vec<String>>> = Mutex::new(None);

/// The identifiers currently disabled, lowercased and sorted.
pub fn Disabled(Environment:&MountainEnvironment) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Value in [
		Environment
			.ApplicationState
			.Configuration
			.GetGlobalMementoValue(DisabledKey),
		Environment
			.ApplicationState
			.Configuration
			.GetWorkSpaceMementoValue(DisabledKey),
	] {
		match Value {
			Some(Each) => collect(&Each, &mut Out),

			None => {},
		}
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Whether one extension identifier is disabled.
pub fn IsDisabled(Environment:&MountainEnvironment, Id:&str) -> bool {
	let Lower = Id.to_lowercase();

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

/// Persist the disabled list under the storage key and update the in-memory
/// map.
pub async fn SetDisabled(Environment:&MountainEnvironment, Ids:&[String]) {
	let Serialized =
		json!(Ids.iter().map(|Id| json!({ "id": Id })).collect::<Vec<_>>());

	let Text =
		serde_json::to_string(&Serialized).unwrap_or_else(|_| "[]".to_string());

	Environment.ApplicationState.Configuration.SetGlobalMementoValue(
		DisabledKey.to_string(),
		Value::String(Text.clone()),
	);

	let Provider:std::sync::Arc<dyn Storage::Provider::Trait> =
		Environment.Require();

	let _ = Provider
		.UpdateStorageValue(
			true,
			DisabledKey.to_string(),
			Some(Value::String(Text)),
		)
		.await;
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

	for Id in &New {
		if !Old.contains(Id) {
			match Extension_Value(Environment, Id) {
				Some(Each) => ToRemove.push(Each),

				None => {},
			}
		}
	}

	for Id in &Old {
		if !New.contains(Id) {
			match Extension_Value(Environment, Id) {
				Some(Each) => ToAdd.push(Each),

				None => {},
			}
		}
	}

	match ToAdd.is_empty() && ToRemove.is_empty() {
		true => {},

		false => {
			crate::IPC::WindServiceHandlers::Extension::NotifyCocoonDeltaExtensions::Fn(
				ToAdd, ToRemove,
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
fn Extension_Value(Environment:&MountainEnvironment, Id:&str) -> Option<Value> {
	let Collection = &Environment.ApplicationState.Extension.ScannedExtensions;

	let Found = match Collection.Get(Id) {
		Some(Each) => Some(Each),

		None => {
			Collection
				.GetAll()
				.into_iter()
				.find(|(Key, _)| Key.eq_ignore_ascii_case(Id))
				.map(|(_, Each)| Each)
		},
	};

	Found.and_then(|Each| serde_json::to_value(Each).ok())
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
					Some(Id) => Out.push(Id.to_lowercase()),

					None => {
						match Item.as_str() {
							Some(Id) => Out.push(Id.to_lowercase()),

							None => {},
						}
					},
				}
			}
		},

		_ => {},
	}
}
