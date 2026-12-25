//! # LibraryMountain::IPC::ReactorCommands::Descriptor::Find: look up a descriptor by wire

/// Finds the descriptor for a wire method string, or `None` when unsupported.
pub fn Fn(Wire:&str) -> Option<&'static CommandDescriptor::Struct> {
	All::Fn().iter().find(|Descriptor| Descriptor.wire == Wire)
}

use super::{All, CommandDescriptor};
