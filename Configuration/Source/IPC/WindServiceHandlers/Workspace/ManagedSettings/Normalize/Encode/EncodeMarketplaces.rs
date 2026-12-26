//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Encode::EncodeMarketplaces: encode marketplace map

/// Encode the `{ name: { source, autoUpdate? } }` marketplace map into the
/// `{ name: source-or-json }` policy dict; malformed entries are dropped.
pub(in crate::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize) fn Fn(
	Value:&Value,
) -> Option<Value> {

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

use serde_json::{Map, Value, json};
