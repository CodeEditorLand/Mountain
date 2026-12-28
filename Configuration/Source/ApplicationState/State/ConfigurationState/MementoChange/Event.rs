//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Event: memento change event

use serde_json::Value;

use super::{Kind::Enum as Kind, Scope::Enum as Scope, Target::Enum as Target};

/// One scoped memento value-change notification.
#[derive(Clone, Debug, PartialEq)]
pub struct Struct {

	/// Scope whose map changed.
	pub Scope:Scope,

	/// Changed key, or `None` for a whole-scope clear.
	pub Key:Option<String>,

	/// Storage target recorded for the key after the change; `None` when the
	/// key has no target metadata (untargeted write, removal or clear-all).
	pub Target:Option<Target>,

	/// `true` when the mutation came from an external source.
	pub External:bool,

	/// Value before the change, when the key was present.
	pub OldValue:Option<Value>,

	/// Value after the change, when the key is present.
	pub NewValue:Option<Value>,

	/// Kind of change.
	pub Kind:Kind,
}
