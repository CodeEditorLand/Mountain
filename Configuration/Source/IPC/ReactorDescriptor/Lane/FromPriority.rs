//! # ReactorDescriptor::Lane::FromPriority: map a channel priority lane at compile time

impl super::Enum {

	/// Map a channel priority lane one-to-one. `const` so descriptor tables are
	/// static slices rather than lazily built `Vec`s.
	pub const fn From_Priority(
		Priority:Common::IPC::Channel::Priority::Enum,
	) -> Self {
		match Priority {
			Common::IPC::Channel::Priority::Enum::High => Self::High,

			Common::IPC::Channel::Priority::Enum::Normal => Self::Normal,

			Common::IPC::Channel::Priority::Enum::Low => Self::Low,
		}
	}
}

impl From<Common::IPC::Channel::Priority::Enum> for super::Enum {

	fn from(Priority:Common::IPC::Channel::Priority::Enum) -> Self {
		Self::From_Priority(Priority)
	}
}
