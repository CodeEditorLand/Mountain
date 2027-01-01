//! # Protocol::Source::Policy::Struct: one policy value.

/// One policy value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePolicy {
	/// The file, relative to Mountain's root.
	pub Source: String,

	/// The line, from one.
	pub Line: usize,

	/// The enclosing free function, or the file itself for an impl method or a
	/// value outside any function.
	pub Owner: String,

	/// The call, as written.
	pub Call: String,

	/// The literal argument.
	pub Value: String,
}
