//! # Protocol::Source::FileType::Struct: one member of the enum.

/// One member of the enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFileType {
	/// The variant name.
	pub Name: String,

	/// The declared value.
	pub Value: u32,
}
