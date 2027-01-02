//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Command: Command
//!
//! Typed writes accepted by one MainThread registry actor. Each variant
//! mirrors one method of the default `Core::Registry::CoreRegistryRowType`
//! surface and carries a one-shot reply completed after the new snapshot is
//! published.

/// Closure applied to one stored JSON value by `Command::Update`.
pub type Change = Box<dyn FnOnce(&mut Value) + Send>;

/// Closure applied to one stored JSON object by `Command::UpdateEntry`.
pub type EntryChange =
	Box<dyn FnOnce(&mut serde_json::Map<String, Value>) + Send>;

/// Typed commands accepted by the MainThread registry reactor.
pub enum Command {
	/// Stores `value` under `key`, replying with the replaced value.
	Insert {
		/// Registry key.
		key: String,

		/// JSON value to store.
		value: Value,

		/// Reports the value that was replaced, if any.
		reply: oneshot::Sender<Option<Value>>,
	},

	/// Removes `key`, replying with the removed value.
	Remove {
		/// Registry key.
		key: String,

		/// Reports the removed value, if any.
		reply: oneshot::Sender<Option<Value>>,
	},

	/// Removes `key` and replies with the value that was stored under it.
	///
	/// `Take` is the remove-and-return operation documented on the registry
	/// contract; an absent key replies with `None`.
	Take {
		/// Registry key.
		key: String,

		/// Reports the taken value, if any.
		reply: oneshot::Sender<Option<Value>>,
	},

	/// Applies `change` to the value stored under `key` when present.
	Update {
		/// Registry key.
		key: String,

		/// Mutation applied to the stored value.
		change: Change,

		/// Reports whether the key was present.
		reply: oneshot::Sender<bool>,
	},

	/// Applies `change` to the object stored under `key`, coercing a missing
	/// or non-object entry to an empty object first; absent keys stay absent.
	UpdateEntry {
		/// Registry key.
		key: String,

		/// Mutation applied to the stored object.
		change: EntryChange,

		/// Reports whether the key was present.
		reply: oneshot::Sender<bool>,
	},

	/// Inserts `patch` when `key` is absent; otherwise shallow-merges object
	/// fields into an object entry or replaces a non-object entry.
	Merge {
		/// Registry key.
		key: String,

		/// Patch merged into or stored as the entry.
		patch: Value,

		/// Reports the stored value after the merge.
		reply: oneshot::Sender<Option<Value>>,
	},

	/// Appends `item` to the array stored under `key`, creating the array when
	/// missing or non-array.
	Append {
		/// Registry key.
		key: String,

		/// Item pushed onto the stored array.
		item: Value,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Appends `item` to the array field `field` of the object stored under
	/// `key`, creating the entry, object and array as needed.
	AppendField {
		/// Registry key.
		key: String,

		/// Object field holding the array.
		field: String,

		/// Item pushed onto the field's array.
		item: Value,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Sets `field` on the object stored under `key`; absent keys stay absent.
	SetField {
		/// Registry key.
		key: String,

		/// Object field to set.
		field: String,

		/// Value stored under the field.
		value: Value,

		/// Reports whether the key was present.
		reply: oneshot::Sender<bool>,
	},

	/// Increments the numeric value stored under `key` by one (starting at
	/// zero when missing or non-numeric) and returns the new value.
	Increment {
		/// Registry key.
		key: String,

		/// Reports the new numeric value.
		reply: oneshot::Sender<u64>,
	},

	/// Removes every entry.
	Clear {
		/// Completes after the empty snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}

use serde_json::Value;
use tokio::sync::oneshot;
