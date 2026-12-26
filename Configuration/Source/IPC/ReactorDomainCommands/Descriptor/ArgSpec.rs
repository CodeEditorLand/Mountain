//! # LibraryMountain::IPC::ReactorDomainCommands::Descriptor::ArgSpec: one declared argument

/// One argument declared by a `CommandDescriptor`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Struct {
	/// Human-facing argument name used in missing/invalid errors.
	pub name:&'static str,

	/// Where the argument comes from.
	pub source:ArgSource::Enum,

	/// Expected decoded kind.
	pub kind:ArgKind::Enum,

	/// Whether a missing argument is an error.
	pub required:bool,
}

use super::{ArgKind, ArgSource};
