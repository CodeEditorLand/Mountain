//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Scope: memento scope

/// Memento storage scope that owns a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MementoChangeScopeEnum {

	/// Global (application-wide) memento storage.
	Global,

	/// Workspace-scoped memento storage.
	WorkSpace,
}

impl MementoChangeScopeEnum {

	/// Lower-case scope name used in logs and event payloads, matching the
	/// existing `sky://storage/changed` payload.
	pub fn AsStr(&self) -> &'static str {
		match self {
			Self::Global => "global",

			Self::WorkSpace => "workspace",
		}
	}
}
