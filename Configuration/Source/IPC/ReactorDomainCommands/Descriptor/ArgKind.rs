//! # LibraryMountain::IPC::ReactorDomainCommands::Descriptor::ArgKind: decoded argument shape

/// The decoded shape of one command argument.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Enum {
	/// Filesystem path, decoded through `PathExtraction::Fn::Fn`.
	Path,

	/// UTF-8 string.
	String,

	/// Any JSON value, carried verbatim.
	Json,

	/// Boolean.
	Bool,

	/// Number.
	Number,

	/// File content payload: a UTF-8 string, a byte-number array, `{ buffer:
	/// [u8...] }` or `{ buffer: "<base64>" }`, decoded through
	/// `BufferBytes::Fn`.
	Content,
}
