//! # Mountain::IPC::WindServiceHandlers::ManagedSettings::NativeUpdatePolicyDefinitions
//!
//! ## What this is
//!
//! Wire method `nativeManagedSettings:updatePolicyDefinitions`: replaces the
//! watched native definition table with the `managedSettings` declarations
//! aggregated from every policy definition in the argument (plus the always-
//! watched control definitions), prunes keys no longer watched, and returns
//! the current native managed settings.
//!
//! ## What it refuses
//!
//! - A non-object argument: returns the current bag unchanged.
//! - A policy definition without a `managedSettings` object: skipped.
//! - An unknown `type`: treated as `String`.

use std::collections::HashMap;

use serde_json::Value;

use super::State;

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Some(Policies) = Arguments.first().and_then(Value::as_object) else {
		return Ok(State::Managed());
	};

	let mut Collected:HashMap<String, State::Kind> = HashMap::new();

	for Policy in Policies.values() {
		let Some(ManagedSettings) =
			Policy.get("managedSettings").and_then(Value::as_object)
		else {
			continue;
		};

		for (Key, Definition) in ManagedSettings {
			let Kind = match Definition.get("type").and_then(Value::as_str) {
				Some("boolean") => State::Kind::Boolean,

				Some("number") => State::Kind::Number,

				_ => State::Kind::String,
			};

			Collected.insert(Key.clone(), Kind);
		}
	}

	for (Key, Kind) in State::Controls() {
		Collected.entry((*Key).to_string()).or_insert(*Kind);
	}

	{
		let mut Table = State::Definitions().lock();

		Table.retain(|Key, _| Collected.contains_key(Key));

		for (Key, Kind) in Collected {
			Table.insert(Key, Kind);
		}
	}

	Ok(State::Managed())
}
