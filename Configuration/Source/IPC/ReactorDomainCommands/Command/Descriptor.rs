//! # LibraryMountain::IPC::ReactorDomainCommands::Command::Descriptor: command to descriptor lookup

impl super::Enum {

	/// The static descriptor describing this command.
	pub fn descriptor(&self) -> &'static CommandDescriptorStruct {
		FindDescriptor(self.wire())
			.expect("every Command variant has a descriptor")
	}
}

use super::super::Descriptor::{
	CommandDescriptor::Struct as CommandDescriptorStruct,
	Find::Fn as FindDescriptor,
};
