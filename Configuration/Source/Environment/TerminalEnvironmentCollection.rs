//! # Mountain::Environment::TerminalEnvironmentCollection: global environment-variable mutation registry
//!
//! ## Contract
//!
//! - `Replace` / `Append` / `Prepend(<ExtensionId>, <Variable>, <Value>)`:
//!   upsert the extension's collection and record a `Mutator` of that kind for
//!   `<Variable>`.
//! - `Delete(<ExtensionId>, <Variable>)` / `Clear(<ExtensionId>)`: remove one
//!   mutation or all mutations for the extension; unknown ids are a no-op.
//! - `SetPersistent(<ExtensionId>, <Persistent>)` /
//!   `SetDescription(<ExtensionId>, <Description>)`: set collection metadata.
//! - `ApplyToEnvironment(<Map>)`: snapshots the registry and applies every
//!   mutation to `<Map>` in snapshot iteration order (`Replace`, `Append` or
//!   `Prepend` against the map's current value).
//! - `ParsePayload(<Value>) -> (String, String, String)`: extracts
//!   `extensionId`, `variable` and `value`; missing fields become empty
//!   strings.
//! - `MUST` keep the registry in process-global state (`OnceLock<BBTreeMap>`);
//!   nothing is persisted to disk.
//!
//! ## Limits
//!
//! - Cross-extension ordering for the same variable is not guaranteed; it
//!   follows registry iteration order.
//! - `Delete` and `Clear` leave an empty extension entry in the registry.
//! - `ParsePayload` ignores `persistent` and `description` payload fields.
//! - `ApplyToEnvironment` does not clear the registry or the map.

use std::{collections::HashMap, sync::OnceLock};

use bbtree::BBTreeMap;
use serde_json::Value;

/// Supported environment variable mutation operations.
///
/// Mirrors VS Code's `EnvironmentVariableMutatorType`:
/// `Replace` sets the value outright, `Append` adds to the inherited value,
/// `Prepend` prefixes the inherited value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MutatorType {
	/// Replaces the variable value entirely, discarding the inherited value.
	Replace = 1,

	/// Appends the value to the inherited variable value.
	Append = 2,

	/// Prepends the value before the inherited variable value.
	Prepend = 3,
}

/// A single environment variable mutation registered by an extension.
///
/// Carries the variable name, the value to apply, and the mutation strategy.
#[derive(Clone, Debug)]
pub struct Mutator {
	/// The name of the environment variable to mutate.
	pub Variable:String,

	/// The value to set, append, or prepend.
	pub Value:String,

	/// The mutation strategy (Replace, Append, or Prepend).
	pub Kind:MutatorType,
}

/// All environment variable mutations registered by a single extension.
///
/// Each extension gets one `ExtensionCollection` holding its mutations along
/// with persistence and description metadata.
#[derive(Clone, Default)]
pub struct ExtensionCollection {
	/// Whether these mutations survive a window reload.
	pub Persistent:bool,

	/// User-facing label for this collection.
	pub Description:Option<String>,

	/// Per-variable mutations registered by this extension.
	pub Mutators:HashMap<String, Mutator>,
}

/// Process-wide registry of per-extension mutation collections.
static Registry:OnceLock<BBTreeMap<String, ExtensionCollection>> =
	OnceLock::new();

/// Returns the initialised process-wide registry.
fn Get() -> &'static BBTreeMap<String, ExtensionCollection> {
	Registry.get_or_init(BBTreeMap::new)
}

/// Replaces the value of a variable for the given extension, discarding any
/// inherited value.
pub fn Replace(ExtensionID:&str, Variable:String, Value:String) {
	let _ = Get().update_or_insert(
		ExtensionID.to_string(),
		ExtensionCollection::default(),
		|_, Entry, _| {
			Entry.Mutators.insert(
				Variable.clone(),
				Mutator { Kind:MutatorType::Replace, Value, Variable },
			);
		},
	);
}

/// Appends `value` to the inherited value of `variable` for the given
/// extension.
pub fn Append(ExtensionID:&str, Variable:String, Value:String) {
	let _ = Get().update_or_insert(
		ExtensionID.to_string(),
		ExtensionCollection::default(),
		|_, Entry, _| {
			Entry.Mutators.insert(
				Variable.clone(),
				Mutator { Kind:MutatorType::Append, Value, Variable },
			);
		},
	);
}

/// Prepends `value` before the inherited value of `variable` for the given
/// extension.
pub fn Prepend(ExtensionID:&str, Variable:String, Value:String) {
	let _ = Get().update_or_insert(
		ExtensionID.to_string(),
		ExtensionCollection::default(),
		|_, Entry, _| {
			Entry.Mutators.insert(
				Variable.clone(),
				Mutator { Kind:MutatorType::Prepend, Value, Variable },
			);
		},
	);
}

/// Removes the variable mutation for `variable` from the given extension's
/// collection. Idempotent: calling for a non-existent variable is a no-op.
pub fn Delete(ExtensionID:&str, Variable:&str) {
	Get().update(ExtensionID, |_, Entry| {
		Entry.Mutators.remove(Variable);
	});
}

/// Removes all variable mutations for the given extension.
pub fn Clear(ExtensionID:&str) {
	Get().update(ExtensionID, |_, Entry| {
		Entry.Mutators.clear();
	});
}

/// Sets whether the given extension's mutations survive a window reload.
pub fn SetPersistent(ExtensionID:&str, Persistent:bool) {
	let _ = Get().update_or_insert(
		ExtensionID.to_string(),
		ExtensionCollection::default(),
		|_, Entry, _| {
			Entry.Persistent = Persistent;
		},
	);
}

/// Sets a user-facing description for the given extension's collection.
pub fn SetDescription(ExtensionID:&str, Description:Option<String>) {
	let _ = Get().update_or_insert(
		ExtensionID.to_string(),
		ExtensionCollection::default(),
		|_, Entry, _| {
			Entry.Description = Description;
		},
	);
}

/// Apply every registered mutation across every extension to the supplied
/// env map. Mutations are deterministic per (extensionID, variable);
/// across extensions the order is iteration-stable but unordered, so
/// avoid relying on cross-extension ordering for the same variable
/// (matches VS Code's documented behavior).
pub fn ApplyToEnvironment(Environment:&mut HashMap<String, String>) {
	let Snapshot:Vec<(String, ExtensionCollection)> =
		Get().range_cloned::<String, _>(..).collect();

	for (_ExtID, Collection) in Snapshot {
		for Mut in Collection.Mutators.values() {
			let Inherited =
				M!(Environment.get(&Mut.Variable).cloned() |> Default);

			let Next = match Mut.Kind {
				MutatorType::Replace => Mut.Value.clone(),

				MutatorType::Append => format!("{}{}", Inherited, Mut.Value),

				MutatorType::Prepend => format!("{}{}", Mut.Value, Inherited),
			};

			Environment.insert(Mut.Variable.clone(), Next);
		}
	}
}

/// Parses the wire payload `{ extensionId, variable, value }` into
/// `(ExtensionID, Variable, Value)`. Missing fields surface as empty strings;
/// the dispatcher discards calls whose ExtensionID is empty.
pub fn ParsePayload(Payload:&Value) -> (String, String, String) {
	let ExtensionID =
		M!(Payload |> Key("extensionId") |> Texted |> Or("") |> Genic);

	let Variable = M!(Payload |> Key("variable") |> Texted |> Or("") |> Genic);

	let Value_ = M!(Payload |> Key("value") |> Texted |> Or("") |> Genic);

	(ExtensionID, Variable, Value_)
}
