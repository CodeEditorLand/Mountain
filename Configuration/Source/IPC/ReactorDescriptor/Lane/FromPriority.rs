//! # ReactorDescriptor::Lane::FromPriority: map a channel priority lane at compile time

impl super::ReactorDescriptorLaneEnum {
	/// Map a channel priority lane one-to-one. `const` so descriptor tables are
	/// static slices rather than lazily built `Vec`s.
	pub const fn From_Priority(
		Priority: Common::IPC::Channel::Priority::ChannelPriorityEnum,
	) -> Self {
		match Priority {
			Common::IPC::Channel::Priority::ChannelPriorityEnum::High => {
				Self::High
			},

			Common::IPC::Channel::Priority::ChannelPriorityEnum::Normal => {
				Self::Normal
			},

			Common::IPC::Channel::Priority::ChannelPriorityEnum::Low => {
				Self::Low
			},
		}
	}
}

impl From<Common::IPC::Channel::Priority::ChannelPriorityEnum>
	for super::ReactorDescriptorLaneEnum
{
	fn from(
		Priority: Common::IPC::Channel::Priority::ChannelPriorityEnum,
	) -> Self {
		Self::From_Priority(Priority)
	}
}
