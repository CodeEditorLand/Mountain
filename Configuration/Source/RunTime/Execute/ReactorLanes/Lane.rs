//! # LibraryMountain::RunTime::Execute::ReactorLanes::Lane: typed execution lane
//!
//! ## Contract
//!
//! - `Enum { Interactive, Normal, Background }`: the closed set of admission
//!   lanes; `Interactive` carries direct user-facing work, `Normal` carries
//!   standard effect and IPC work, `Background` carries deferrable work.
//! - `From<Echo::Task::Priority::Enum>` and
//!   `From<Common::IPC::Channel::Priority::Enum>` map `High -> Interactive`,
//!   `Normal -> Normal`, `Low -> Background` one-to-one.
//! - `Index` returns the lane's fixed slot `0..=2`; `Capacity` returns the
//!   lane's compiled default permit count from `Capacity::Base`.
//!
//! ## Limits
//!
//! - Carries no numeric scheduling rank: lane priority orders admission only.
//! - Echo's `High`/`Low` names are deliberately not reused so callers cannot
//!   mistake a lane for an Echo scheduler priority.

/// The admission lane of a bounded execution task.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Enum {

	/// Direct user-facing work; bounded by `Capacity::Interactive` (64).
	Interactive,

	/// Standard effect and IPC work; bounded by `Capacity::Normal` (128).
	Normal,

	/// Background or deferrable work; bounded by `Capacity::Background` (32).
	Background,
}

impl Enum {

	/// Fixed slot index of this lane in the registry.
	pub const fn Index(self) -> usize {
		match self {
			Self::Interactive => 0,

			Self::Normal => 1,

			Self::Background => 2,
		}
	}

	/// Compiled default permit count for this lane.
	pub fn Capacity(self) -> usize { super::Capacity::Base(self) }
}

impl From<Echo::Task::Priority::Enum> for Enum {

	fn from(Priority:Echo::Task::Priority::Enum) -> Self {
		match Priority {
			Echo::Task::Priority::Enum::High => Self::Interactive,

			Echo::Task::Priority::Enum::Normal => Self::Normal,

			Echo::Task::Priority::Enum::Low => Self::Background,
		}
	}
}

impl From<Common::IPC::Channel::Priority::Enum> for Enum {

	fn from(Priority:Common::IPC::Channel::Priority::Enum) -> Self {
		match Priority {
			Common::IPC::Channel::Priority::Enum::High => Self::Interactive,

			Common::IPC::Channel::Priority::Enum::Normal => Self::Normal,

			Common::IPC::Channel::Priority::Enum::Low => Self::Background,
		}
	}
}
