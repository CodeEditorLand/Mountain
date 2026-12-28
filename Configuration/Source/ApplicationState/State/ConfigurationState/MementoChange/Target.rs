//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Target: memento storage target

/// Storage target metadata for a memento key, mirroring VS Code's
/// `StorageTarget`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {

	/// User-specific value that may sync across machines.
	User,

	/// Machine-specific value that never syncs.
	Machine,
}

impl Enum {

	/// Lower-case target name used in logs.
	pub fn AsStr(&self) -> &'static str {
		match self {
			Self::User => "user",

			Self::Machine => "machine",
		}
	}

	/// Numeric marker stored in VS Code's `TARGET_KEY` JSON map
	/// (`StorageTarget.USER = 0`, `StorageTarget.MACHINE = 1`).
	pub fn AsMarker(&self) -> u8 {
		match self {
			Self::User => 0,

			Self::Machine => 1,
		}
	}

	/// Converts a numeric marker from VS Code's `TARGET_KEY` JSON map.
	pub fn FromMarker(Marker:u8) -> Option<Self> {
		match Marker {
			0 => Some(Self::User),

			1 => Some(Self::Machine),

			_ => None,
		}
	}
}
