//! # LibraryMountain::RunTime::Execute::ReactorLanes::Lane: typed execution lane adapter
//!
//! ## Contract
//!
//! - `Enum { Interactive, Normal, Background }`: the closed set of admission
//!   lanes; `Interactive` carries direct user-facing work, `Normal` carries
//!   standard effect and IPC work, `Background` carries deferrable work.
//! - `Class` maps each Mountain lane to the one owner
//!   `Hosted::Execution::Lane::ReactorLanesLaneEnum`; the owner's registry,
//!   semaphores and counters are shared, not copied.
//! - `From<Echo::Task::Priority::TaskPriorityEnum>` and
//!   `From<Common::IPC::Channel::Priority::ChannelPriorityEnum>` map `High ->
//!   Interactive`, `Normal -> Normal`, `Low -> Background` one-to-one.
//! - `Index` returns the lane's fixed slot `0..=2`; `Capacity` returns the
//!   lane's compiled default permit count from `Capacity::Base`.
//!
//! ## Limits
//!
//! - Carries no numeric scheduling rank: lane priority orders admission only.
//! - Echo's `High`/`Low` names are deliberately not reused so callers cannot
//!   mistake a lane for an Echo scheduler priority.
//! - Product priority conversions stay here; the domain-neutral owner lives in
//!   `Hosted::Execution::Lane`.

/// The admission lane of a bounded execution task.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ReactorLanesLaneEnum {
	/// Direct user-facing work; bounded by `Capacity::Interactive` (64).
	Interactive,

	/// Standard effect and IPC work; bounded by `Capacity::Normal` (128).
	Normal,

	/// Background or deferrable work; bounded by `Capacity::Background` (32).
	Background,
}

impl ReactorLanesLaneEnum {
	/// Fixed slot index of this lane in the registry.
	pub const fn Index(self) -> usize {
		match self {
			Self::Interactive => 0,

			Self::Normal => 1,

			Self::Background => 2,
		}
	}

	/// The shared `Hosted::Execution` lane for this Mountain lane.
	pub const fn Class(self) -> Hosted::Execution::Lane::ExecutionLane {
		match self {
			Self::Interactive => {
				Hosted::Execution::Lane::ExecutionLane::Interactive
			},

			Self::Normal => Hosted::Execution::Lane::ExecutionLane::Normal,

			Self::Background => {
				Hosted::Execution::Lane::ExecutionLane::Background
			},
		}
	}

	/// Compiled default permit count for this lane.
	pub fn Capacity(self) -> usize { super::Capacity::Base(self) }
}

impl From<Echo::Task::Priority::TaskPriorityEnum> for ReactorLanesLaneEnum {
	fn from(Priority: Echo::Task::Priority::TaskPriorityEnum) -> Self {
		match Priority {
			Echo::Task::Priority::TaskPriorityEnum::High => Self::Interactive,

			Echo::Task::Priority::TaskPriorityEnum::Normal => Self::Normal,

			Echo::Task::Priority::TaskPriorityEnum::Low => Self::Background,
		}
	}
}

impl From<Common::IPC::Channel::Priority::ChannelPriorityEnum>
	for ReactorLanesLaneEnum
{
	fn from(
		Priority: Common::IPC::Channel::Priority::ChannelPriorityEnum,
	) -> Self {
		match Priority {
			Common::IPC::Channel::Priority::ChannelPriorityEnum::High => {
				Self::Interactive
			},

			Common::IPC::Channel::Priority::ChannelPriorityEnum::Normal => {
				Self::Normal
			},

			Common::IPC::Channel::Priority::ChannelPriorityEnum::Low => {
				Self::Background
			},
		}
	}
}
