//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Event: memento change event
//!
//! ## Contract
//!
//! - `Struct = Container<MementoChangeEventKind>`
//!   (`Row<MementoChangeEventKind>`): one canonical scoped memento value-change
//!   notification row whose `Body` (`EventFields`) carries `Scope`, optional
//!   `Key` (None for a whole-scope clear), optional `Target` metadata,
//!   `External`, optional `OldValue`/`NewValue` and the closed change `Kind`.
//! - `New(Scope, Key, Target, External, OldValue, NewValue, Kind)` builds one
//!   event row with a process-unique `NoticeID`
//!   (`MementoChangeEvent:<Scope>:<sequence>`).

/// Typed body of one memento value-change event row.
#[derive(Clone, Debug, PartialEq)]
pub struct EventFields {
	/// Scope whose map changed.
	pub Scope: Scope,

	/// Changed key, or `None` for a whole-scope clear.
	pub Key: Option<String>,

	/// Storage target recorded for the key after the change; `None` when the
	/// key has no target metadata (untargeted write, removal or clear-all).
	pub Target: Option<Target>,

	/// `true` when the mutation came from an external source.
	pub External: bool,

	/// Value before the change, when the key was present.
	pub OldValue: Option<Value>,

	/// Value after the change, when the key is present.
	pub NewValue: Option<Value>,

	/// Kind of change.
	pub Kind: Kind,
}

/// Canonical Container subject kind for one memento value-change event row.
Common::Define_Notice_Kind!(
	MementoChangeEventKind,
	"MementoChangeEvent",
	EventFields
);

/// One scoped memento value-change notification: canonical
/// `Container<MementoChangeEventKind>` row.
pub type MementoChangeEventRow = Common::Notice::Row<MementoChangeEventKind>;

static Next_Identity: std::sync::atomic::AtomicU64 =
	std::sync::atomic::AtomicU64::new(0);

/// Builds one memento value-change event row with a process-unique canonical
/// identity.
pub fn New(
	Scope: Scope,

	Key: Option<String>,

	Target: Option<Target>,

	External: bool,

	OldValue: Option<Value>,

	NewValue: Option<Value>,

	Kind: Kind,
) -> MementoChangeEventRow {
	let Sequence =
		Next_Identity.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

	MementoChangeEventRow::From_Body(
		format!("MementoChangeEvent:{}:{}", Scope.As_Str(), Sequence),
		EventFields { Scope, Key, Target, External, OldValue, NewValue, Kind },
	)
}

use serde_json::Value;

use super::{
	Kind::MementoChangeKindEnum as Kind,
	Scope::MementoChangeScopeEnum as Scope,
	Target::Enum as Target,
};
