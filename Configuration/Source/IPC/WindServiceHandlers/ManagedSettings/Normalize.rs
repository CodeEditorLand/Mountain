//! # LibraryMountain::IPC::WindServiceHandlers::ManagedSettings::Normalize: flatten managed settings into a dot-key bag
//!
//! ## Contract
//!
//! - `Raw(<Value>) -> Value`: returns the value unchanged when it is a JSON
//!   object, otherwise `{}`.
//! - `Managed(<Raw>) -> Value`: normalizes a managed-settings object into the
//!   canonical dot-key bag; scalar leaves flatten into dot keys, structured
//!   settings (`permissions.*`, `vscode.allowedHarnesses`, sandbox host/path
//!   lists, `enabledPlugins`, `strictKnownMarketplaces`, MCP allow/deny lists,
//!   `extraKnownMarketplaces`, `telemetry.resourceAttributes`/`headers`,
//!   `autoTier`, `fusionTier`) are carried as JSON strings, and an
//!   object-shaped `telemetry`/`communication` block with no leaves keeps a
//!   `{}` anchor.
//! - Refuses a non-object document by returning `{}` (mechanism: `match`/
//!   `Option`).
//! - Refuses a structured setting of the wrong shape by omitting it, except
//!   pass-through keys which are carried whatever their shape (mechanism:
//!   `match`/`Option`).
//! - Refuses prototype-polluting keys (`__proto__`, `constructor`, `prototype`)
//!   in encoded maps by skipping them (mechanism: `match`/ `continue`).
//!
//! ## Limits
//!
//! - Does not validate keys or values beyond the shape rules above; future
//!   permission keys with no scalar leaves are carried as serialized JSON.
//! - Does not merge channels or decide precedence; it only normalizes one
//!   document.
//!
//! Because: the key set and encoders mirror the pinned VS Code
//! `normalizeManagedSettings` so policy consumers see the same dot-key bag.

use serde_json::{Map, Value, json};

/// Keys selected whole from one channel, as in the upstream
/// `MANAGED_SETTINGS_WHOLE_BLOCK_KEYS`.
const WholeBlocks:&[&str] = &["telemetry", "communication"];

/// How a structured setting's value becomes a canonical JSON string.
#[derive(Clone, Copy)]
enum Encode {

	/// Carry the value whatever its shape.
	Pass,

	/// Carry only an array value.
	Array,

	/// Carry only an object value.
	Object,

	/// Carry an object of strings (numbers/booleans stringified).
	StringMap,

	/// Carry the `{ name: { source, autoUpdate? } }` marketplace map as the
	/// `{ name: source-or-json }` policy dict.
	ExtraMarketplaces,
}

/// Structured managed-settings keys and their encoders, mirroring the
/// upstream `STRUCTURED_MANAGED_SETTINGS` table.
const Structured:&[(&str, Encode)] = &[
	("permissions.ask", Encode::Pass),

	("permissions.allow", Encode::Pass),

	("permissions.deny", Encode::Pass),

	("vscode.allowedHarnesses", Encode::Pass),

	("sandbox.userPolicy.network.allowedHosts", Encode::Array),

	("sandbox.userPolicy.filesystem.readwritePaths", Encode::Array),

	("sandbox.userPolicy.filesystem.readonlyPaths", Encode::Array),

	("sandbox.userPolicy.filesystem.deniedPaths", Encode::Array),

	("autoTier", Encode::Pass),

	("fusionTier", Encode::Pass),

	("enabledPlugins", Encode::Object),

	("strictKnownMarketplaces", Encode::Array),

	("allowedMcpServers", Encode::Array),

	("deniedMcpServers", Encode::Array),

	("extraKnownMarketplaces", Encode::ExtraMarketplaces),

	("telemetry.resourceAttributes", Encode::StringMap),

	("telemetry.headers", Encode::StringMap),
];

/// The raw document when it is a JSON object, otherwise `{}`.
pub fn Raw(Value:&Value) -> Value {

	match Value.is_object() {
		true => Value.clone(),

		false => json!({}),
	}
}

/// Normalize a raw managed-settings object into the canonical dot-key bag.
pub fn Managed(Raw:&Value) -> Value {

	let Some(RawMap) = Raw.as_object() else {
		return json!({});
	};

	let mut ScalarRest = Raw.clone();

	let mut PresentBlocks:Vec<&str> = Vec::new();

	for Block in WholeBlocks {
		match RawMap.get(*Block).is_some_and(Value::is_object) {
			true => PresentBlocks.push(Block),

			false => {
				if let Some(Map) = ScalarRest.as_object_mut() {
					Map.remove(*Block);
				}
			},
		}
	}

	for (Key, _) in Structured {
		RemoveNested(&mut ScalarRest, Key);
	}

	let mut Result = Map::new();

	Flatten(&ScalarRest, None, &mut Result);

	for (Key, Kind) in Structured {
		if let Some(Value) = ReadNested(Raw, Key) {
			if let Some(Encoded) = EncodeValue(Value, *Kind) {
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

/// Read a (possibly nested) dot-separated key from an object.
fn ReadNested<'A>(Object:&'A Value, Dotted:&str) -> Option<&'A Value> {

	let mut Current = Object;

	for Segment in Dotted.split('.') {
		Current = Current.as_object()?.get(Segment)?;
	}

	Some(Current)
}

/// Remove a (possibly nested) dot-separated key from an object in place.
fn RemoveNested(Object:&mut Value, Dotted:&str) {

	let Some(Dot) = Dotted.find('.') else {
		if let Some(Map) = Object.as_object_mut() {
			Map.remove(Dotted);
		}

		return;
	};

	let Head = &Dotted[..Dot];

	let Tail = &Dotted[Dot + 1..];

	let Some(Map) = Object.as_object_mut() else {
		return;
	};

	let Some(Child) = Map.get_mut(Head) else {
		return;
	};

	if Child.is_object() {
		RemoveNested(Child, Tail);
	}
}

/// Flatten scalar leaves into dot-separated keys.
fn Flatten(Value:&Value, Prefix:Option<&str>, Out:&mut Map<String, Value>) {

	match Value {
		Value::String(_) | Value::Number(_) | Value::Bool(_) => {
			if let Some(Key) = Prefix {
				Out.insert(Key.to_string(), Value.clone());
			}
		},

		Value::Object(Map) => {
			for (Key, Child) in Map {
				Flatten(
					Child,

					Some(
						&(match Prefix {
							Some(Head) => format!("{Head}.{Key}"),

							None => Key.clone(),
						}),
					),

					Out,
				);
			}
		},

		_ => {},
	}
}

/// Encode one structured setting value, or `None` when its shape is refused.
fn EncodeValue(Value:&Value, Kind:Encode) -> Option<Value> {

	match Kind {
		Encode::Pass => Some(Value.clone()),

		Encode::Array => {
			match Value.is_array() {
				true => Some(Value.clone()),

				false => None,
			}
		},

		Encode::Object => {
			match Value.is_object() {
				true => Some(Value.clone()),

				false => None,
			}
		},

		Encode::StringMap => {
			match Value.as_object() {
				Some(Map) => {
					let mut Out = Map::new();

					for (Key, Child) in Map {
						if matches!(
							Key.as_str(),

							"__proto__" | "constructor" | "prototype"
						) {
							continue;
						}

						match Child {
							Value::String(Text) => {
								Out.insert(
									Key.clone(),

									Value::String(Text.clone()),
								);
							},

							Value::Number(Number) => {
								Out.insert(
									Key.clone(),

									Value::String(Number.to_string()),
								);
							},

							Value::Bool(Flag) => {
								Out.insert(
									Key.clone(),

									Value::String(Flag.to_string()),
								);
							},

							_ => {},
						}
					}

					Some(Value::Object(Out))
				},

				None => None,
			}
		},

		Encode::ExtraMarketplaces => EncodeMarketplaces(Value),
	}
}

/// Encode the `{ name: { source, autoUpdate? } }` marketplace map into the
/// `{ name: source-or-json }` policy dict; malformed entries are dropped.
fn EncodeMarketplaces(Value:&Value) -> Option<Value> {

	let Map = Value.as_object()?;

	let mut Out = Map::new();

	for (Name, Entry) in Map {
		if matches!(Name.as_str(), "__proto__" | "constructor" | "prototype") {
			continue;
		}

		let Some(Entry) = Entry.as_object() else {
			continue;
		};

		let Some(Source) = Entry.get("source").and_then(Value::as_object)

		else {
			continue;
		};

		let Base = match Source.get("source").and_then(Value::as_str) {
			Some("github") => Source.get("repo").and_then(Value::as_str),

			Some("git") => Source.get("url").and_then(Value::as_str),

			_ => None,
		};

		let Some(Base) = Base else {
			continue;
		};

		let Location = match Source.get("ref").and_then(Value::as_str) {
			Some(Reference) => format!("{Base}#{Reference}"),

			None => Base.to_string(),
		};

		Out.insert(
			Name.clone(),

			Value::String(
				match Entry.get("autoUpdate").and_then(Value::as_bool) {
					Some(Flag) => {
						match serde_json::to_string(
							&json!({ "autoUpdate": Flag, "source": Location }),
						) {
							Ok(Text) => Text,

							Err(_) => Location,
						}
					},

					None => Location,
				},
			),
		);
	}

	match Out.is_empty() {
		true => None,

		false => Some(Value::Object(Out)),
	}
}

#[cfg(test)]
/// Tests that prove scalar flattening, structured encoding, whole-block
/// anchoring and non-object handling.
mod Test {
	use serde_json::json;

	use super::*;

	/// Scalar leaves flatten into dot keys; structured keys become JSON
	/// strings.
	#[test]
	fn scalar_leaves_flatten_and_structured_keys_encode() {
		// `vscode.allowedHarnesses` is nested upstream (`readNestedManagedKey`
		// splits on `.`); a flat literal key with a dot is not a structured
		// key.
		let Raw = json!({
			"permissions": { "allow": ["Bash(ls)"], "defaultMode": "assisted" },
			"telemetry": { "enabled": true },
			"vscode": { "allowedHarnesses": ["local"] },
		});

		let Bag = Managed(&Raw);

		assert_eq!(Bag["permissions.defaultMode"], "assisted");

		assert_eq!(Bag["permissions.allow"], "[\"Bash(ls)\"]");

		assert_eq!(Bag["telemetry.enabled"], true);

		assert_eq!(Bag["vscode.allowedHarnesses"], "[\"local\"]");
	}

	/// An object-shaped whole block with no leaves keeps a `{}` anchor.
	#[test]
	fn empty_whole_block_keeps_an_anchor() {
		assert_eq!(
			Managed(&json!({ "communication": {} }))["communication"],

			"{}"
		);
	}

	/// A non-object document normalizes to an empty bag.
	#[test]
	fn non_object_document_is_empty() {
		assert_eq!(Managed(&json!([1, 2, 3])), json!({}));

		assert_eq!(Raw(&json!("text")), json!({}));
	}
}
