//! Global registry of per-extension `EnvironmentVariableCollection`
//! mutations.
//!
//! Each extension that calls `context.environmentVariableCollection.replace(
//! variable, value)` lands a `Mutator` in this registry keyed by
//! `(ExtensionID, VariableName)`. Every PTY spawn consults the registry
//! and applies the accumulated mutations to the child env BEFORE the
//! shell process is launched, so terminals created after an extension's
//! activation observe the env it requested.
//!
//! Persistence: `persistent=true` mutations survive a window reload via
//! Mountain's storage provider (key
//! `__envCollection:<extensionID>`). Non-persistent mutations live only
//! for the current session.
//!
//! Wire format matches VS Code's `EnvironmentVariableMutator`:
//!   • Type::Replace (1) - set to `value`, ignore inherited
//!   • Type::Append  (2) - `inherited + value`
//!   • Type::Prepend (3) - `value + inherited`
//!
//! `applyAtProcessCreation` (default true) is the only application
//! point in the Tauri+PTY world; the upstream `applyAtShellIntegration`
//! second-chance hook is irrelevant when we already control the spawn.

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
};

use FactoryMacro::T;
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

static REGISTRY:OnceLock<Mutex<HashMap<String, ExtensionCollection>>> =
	OnceLock::new();

fn Get() -> &'static Mutex<HashMap<String, ExtensionCollection>> {
	REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Replaces the value of a variable for the given extension, discarding any
/// inherited value.
pub fn Replace(ExtensionID:&str, Variable:String, Value:String) {
	match Get().lock() {
		Ok(mut Guard) => {
			let Entry = Guard.entry(ExtensionID.to_string()).or_default();

			Entry.Mutators.insert(
				Variable.clone(),
				Mutator { Variable, Value, Kind:MutatorType::Replace },
			);
		},

		Err(_) => {},
	}
}

/// Appends `value` to the inherited value of `variable` for the given
/// extension.
pub fn Append(ExtensionID:&str, Variable:String, Value:String) {
	match Get().lock() {
		Ok(mut Guard) => {
			let Entry = Guard.entry(ExtensionID.to_string()).or_default();

			Entry.Mutators.insert(
				Variable.clone(),
				Mutator { Variable, Value, Kind:MutatorType::Append },
			);
		},

		Err(_) => {},
	}
}

/// Prepends `value` before the inherited value of `variable` for the given
/// extension.
pub fn Prepend(ExtensionID:&str, Variable:String, Value:String) {
	match Get().lock() {
		Ok(mut Guard) => {
			let Entry = Guard.entry(ExtensionID.to_string()).or_default();

			Entry.Mutators.insert(
				Variable.clone(),
				Mutator { Variable, Value, Kind:MutatorType::Prepend },
			);
		},

		Err(_) => {},
	}
}

/// Removes the variable mutation for `variable` from the given extension's
/// collection. Idempotent: calling for a non-existent variable is a no-op.
pub fn Delete(ExtensionID:&str, Variable:&str) {
	match Get().lock() {
		Ok(mut Guard) => {
			match Guard.get_mut(ExtensionID) {
				Some(Entry) => {
					Entry.Mutators.remove(Variable);
				},

				None => {},
			}
		},

		Err(_) => {},
	}
}

/// Removes all variable mutations for the given extension.
pub fn Clear(ExtensionID:&str) {
	match Get().lock() {
		Ok(mut Guard) => {
			match Guard.get_mut(ExtensionID) {
				Some(Entry) => {
					Entry.Mutators.clear();
				},

				None => {},
			}
		},

		Err(_) => {},
	}
}

/// Sets whether the given extension's mutations survive a window reload.
pub fn SetPersistent(ExtensionID:&str, Persistent:bool) {
	match Get().lock() {
		Ok(mut Guard) => {
			let Entry = Guard.entry(ExtensionID.to_string()).or_default();

			Entry.Persistent = Persistent;
		},

		Err(_) => {},
	}
}

/// Sets a user-facing description for the given extension's collection.
pub fn SetDescription(ExtensionID:&str, Description:Option<String>) {
	match Get().lock() {
		Ok(mut Guard) => {
			let Entry = Guard.entry(ExtensionID.to_string()).or_default();

			Entry.Description = Description;
		},

		Err(_) => {},
	}
}

/// Apply every registered mutation across every extension to the supplied
/// env map. Mutations are deterministic per (extensionID, variable);
/// across extensions the order is iteration-stable but unordered, so
/// avoid relying on cross-extension ordering for the same variable
/// (matches VS Code's documented behavior).
pub fn ApplyToEnvironment(Environment:&mut HashMap<String, String>) {
	let Snapshot = match Get().lock() {
		Ok(Guard) => Guard.clone(),

		Err(_) => return,
	};

	for (_ExtID, Collection) in Snapshot {
		for Mut in Collection.Mutators.values() {
			let Inherited =
				T!(Environment.get(&Mut.Variable).cloned() |> Default);

			let Next = match Mut.Kind {
				MutatorType::Replace => Mut.Value.clone(),

				MutatorType::Append => format!("{}{}", Inherited, Mut.Value),

				MutatorType::Prepend => format!("{}{}", Mut.Value, Inherited),
			};

			Environment.insert(Mut.Variable.clone(), Next);
		}
	}
}

/// Parse the wire payload `{ extensionID, variable, value, persistent,
/// description }` into a uniform tuple. Missing fields surface as empty
/// strings / None; the dispatcher discards calls whose ExtensionID is
/// empty.
pub fn ParsePayload(Payload:&Value) -> (String, String, String) {
	let ExtensionID = Payload
		.get("extensionId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Variable = Payload
		.get("variable")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Value_ =
		Payload.get("value").and_then(|V| V.as_str()).unwrap_or("").to_string();

	(ExtensionID, Variable, Value_)
}
