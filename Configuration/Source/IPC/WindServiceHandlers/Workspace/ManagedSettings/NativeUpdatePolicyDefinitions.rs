//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::NativeUpdatePolicyDefinitions: replace watched policy definitions
//!
//! ## Contract
//!
//! - `Fn(<Arguments>) -> Result<Value, String>`: handles wire method
//!   `nativeManagedSettings:updatePolicyDefinitions`; replaces the watched
//!   definition table with `managedSettings` declarations from every policy in
//!   the first argument plus the always-watched control definitions, prunes
//!   keys no longer watched, and returns the current native managed settings.
//! - Refuses a non-object first argument by returning the current bag unchanged
//!   (mechanism: `let ... else`).
//! - Skips a policy definition with no `managedSettings` object and treats an
//!   unknown setting `type` as `State::Policy::Kind::Enum::String` (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Does not validate setting values against their declared kind.
//! - Returns `Ok`; the `Result` is the wire-handler signature.

/// Replaces the watched policy definition table and returns the current bag.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let Some(Policies) = Arguments.first().and_then(Value::as_object) else {
		return Ok(State::Policy::Managed::Fn());
	};

	let mut Collected: BBTreeMap<String, State::Policy::Kind::PolicyKindEnum> =
		BBTreeMap::new();

	for Policy in Policies.values() {
		let Some(ManagedSettings) =
			Policy.get("managedSettings").and_then(Value::as_object)
		else {
			continue;
		};

		for (Key, Definition) in ManagedSettings {
			Collected.insert(
				Key.clone(),
				match Definition.get("type").and_then(Value::as_str) {
					Some("boolean") => {
						State::Policy::Kind::PolicyKindEnum::Boolean
					},

					Some("number") => {
						State::Policy::Kind::PolicyKindEnum::Number
					},

					_ => State::Policy::Kind::PolicyKindEnum::String,
				},
			);
		}
	}

	for (Key, Kind) in State::Policy::Controls::Fn() {
		Collected.entry((*Key).to_string()).or_insert(*Kind);
	}

	{
		let mut Table = State::Policy::Definitions::Fn().lock();

		*Table = std::mem::take(&mut *Table)
			.into_iter()
			.filter(|(Key, _)| Collected.contains_key(Key))
			.collect();

		for (Key, Kind) in Collected {
			Table.insert(Key, Kind);
		}
	}

	Ok(State::Policy::Managed::Fn())
}

use serde_json::Value;
use bbtree::unsync::BBTreeMap;

use super::State;
