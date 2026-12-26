//! # LibraryMountain::IPC::ReactorDomainCommands::Descriptor::Lane::FromPriority: map a channel priority lane

impl From<Common::IPC::Channel::Priority::Enum> for super::Enum {
	fn from(Priority:Common::IPC::Channel::Priority::Enum) -> Self {
		match Priority {
			Common::IPC::Channel::Priority::Enum::High => Self::High,

			Common::IPC::Channel::Priority::Enum::Normal => Self::Normal,

			Common::IPC::Channel::Priority::Enum::Low => Self::Low,
		}
	}
}
