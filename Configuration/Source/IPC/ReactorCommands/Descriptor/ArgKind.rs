//! # LibraryMountain::IPC::ReactorCommands::Descriptor::ArgKind: decoded argument shape

/// The decoded shape of one command argument.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Enum {
	/// Filesystem path, decoded through `PathExtraction::Fn::Fn`.
	Path,

	/// UTF-8 string.
	String,

	/// Any JSON value.
	Json,

	/// Boolean.
	Bool,

	/// Number.
	Number,
}
