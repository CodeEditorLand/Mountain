//! # LibraryMountain::RunTime::Execute::ReactorLanes::Test::LaneMapping: priority-to-lane mapping
//!
//! ## Contract
//!
//! - Echo `High`/`Normal`/`Low` map to `Interactive`/`Normal`/`Background`.
//! - Common channel `High`/`Normal`/`Low` map to the same lanes.
//! - Default capacities are 64/128/32 and `Handle::Capacity` reports the
//!   configured value per lane.

use super::super::{
	Capacity,
	Handle::Handle,
	Lane::ReactorLanesLaneEnum as Lane,
};

#[test]
fn EchoPrioritiesMapToTypedLanes() {
	assert_eq!(
		Lane::from(Echo::Task::Priority::TaskPriorityEnum::High),
		Lane::Interactive
	);

	assert_eq!(
		Lane::from(Echo::Task::Priority::TaskPriorityEnum::Normal),
		Lane::Normal
	);

	assert_eq!(
		Lane::from(Echo::Task::Priority::TaskPriorityEnum::Low),
		Lane::Background
	);
}

#[test]
fn ChannelPrioritiesMapToTypedLanes() {
	use Common::IPC::Channel::Priority::ChannelPriorityEnum as ChannelPriority;

	assert_eq!(Lane::from(ChannelPriority::High), Lane::Interactive);

	assert_eq!(Lane::from(ChannelPriority::Normal), Lane::Normal);

	assert_eq!(Lane::from(ChannelPriority::Low), Lane::Background);
}

#[test]
fn DefaultCapacitiesAre64_128_32() {
	assert_eq!(Capacity::Base(Lane::Interactive), 64);

	assert_eq!(Capacity::Base(Lane::Normal), 128);

	assert_eq!(Capacity::Base(Lane::Background), 32);

	assert_eq!(Lane::Interactive.Capacity(), 64);

	assert_eq!(Lane::Normal.Capacity(), 128);

	assert_eq!(Lane::Background.Capacity(), 32);

	let Lanes = Handle::New([64, 128, 32]);

	assert_eq!(Lanes.Capacity(Lane::Interactive), 64);

	assert_eq!(Lanes.Capacity(Lane::Normal), 128);

	assert_eq!(Lanes.Capacity(Lane::Background), 32);
}
