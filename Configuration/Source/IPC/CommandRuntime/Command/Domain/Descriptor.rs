//! # LibraryMountain::IPC::CommandRuntime::Command::Domain::Descriptor: command to descriptor lookup

impl super::Enum {

	/// The static descriptor describing this command.
	pub fn descriptor(&self) -> &'static CommandDescriptorStruct {
		crate::IPC::CommandRuntime::Slice::Enum::Domain
			.Find(self.wire())
			.expect("every domain Command variant has a descriptor")
	}
}

use crate::IPC::CommandDescriptor::CommandDescriptor::CommandDescriptor as CommandDescriptorStruct;
