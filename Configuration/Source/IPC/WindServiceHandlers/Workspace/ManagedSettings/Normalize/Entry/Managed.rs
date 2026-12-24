//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Entry::Managed: normalize managed settings
//!

/// Normalize a raw managed-settings object into the canonical dot-key bag.
pub fn Fn(Raw:&Value) -> Value {
	let Some(RawMap) = Raw.as_object() else {
		return json!({});
	};

	let mut ScalarRest = Raw.clone();

	let mut PresentBlocks:Vec<&str> = Vec::new();

	for Block in WholeBlocks::Const {
		match RawMap.get(*Block).is_some_and(Value::is_object) {
			true => PresentBlocks.push(Block),

			false => {
				if let Some(Map) = ScalarRest.as_object_mut() {
					Map.remove(*Block);
				}
			},
		}
	}

	for (Key, _) in Structured::Const {
		RemoveNested::Fn(&mut ScalarRest, Key);
	}

	let mut Result = Map::new();

	Flatten::Fn(&ScalarRest, None, &mut Result);

	for (Key, Kind) in Structured::Const {
		if let Some(Value) = ReadNested::Fn(Raw, Key) {
			if let Some(Encoded) = EncodeValue::Fn(Value, *Kind) {
				if let Ok(Text) = serde_json::to_string(&Encoded) {
					Result.insert((*Key).to_string(), Value::String(Text));
				}
			}
		}
	}

	for Block in PresentBlocks {
		if !Result.keys().any(|Key| {
			Key.as_str() == Block || Key.starts_with(&format!("{Block}."))
		}) {
			Result.insert(Block.to_string(), Value::String("{}".to_string()));
		}
	}

	// Preserve future permission keys even when their values contain no scalar
	// leaves.
	if let Some(Permissions) =
		RawMap.get("permissions").and_then(Value::as_object)
	{
		for (Key, Value) in Permissions {
			let Flat = format!("permissions.{Key}");

			let Present = Result.keys().any(|Existing| {
				*Existing == Flat || Existing.starts_with(&format!("{Flat}."))
			});

			if !Present {
				if let Ok(Text) = serde_json::to_string(Value) {
					Result.insert(Flat, Value::String(Text));
				}
			}
		}
	}

	Value::Object(Result)
}

use serde_json::{Map, Value, json};

use super::super::Contract::{Structured, WholeBlocks};
use super::super::Encode::EncodeValue;
use super::super::Flatten::{Flatten, ReadNested, RemoveNested};
