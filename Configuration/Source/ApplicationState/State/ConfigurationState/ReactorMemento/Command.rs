//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReactorMemento::Command: Command

use std::collections::HashMap;

use serde_json::Value;

use tokio::sync::oneshot;

/// Typed commands accepted by one memento scope's reactor.
pub enum Command {

	/// Reads the value stored under `key`.
	GetValue {
		/// Memento key to read.
		key:String,

		/// Completes with the stored value, or `None` when absent.
		reply:oneshot::Sender<Option<Value>>,
	},

	/// Reads a detached copy of the whole memento map.
	GetAll {
		/// Completes with every entry in ascending key order.
		reply:oneshot::Sender<HashMap<String, Value>>,
	},

	/// Inserts or overwrites the value stored under `key`.
	SetValue {
		/// Memento key to write.
		key:String,

		/// Value to store under `key`.
		value:Value,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Removes the value stored under `key`, if any.
	ClearValue {
		/// Memento key to remove.
		key:String,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Replaces every entry of the map with `storage`.
	ReplaceAll {
		/// Complete replacement map for the scope.
		storage:HashMap<String, Value>,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Removes every entry from the map.
	ClearAll {
		/// Completes after the empty snapshot has been published.
		reply:oneshot::Sender<()>,
	},
}
