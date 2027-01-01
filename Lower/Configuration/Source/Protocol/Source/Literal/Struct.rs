//! # Protocol::Source::Literal::Struct: one literal occurrence.

/// One literal occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLiteral {
	/// The file, relative to Mountain's root.
	pub Source: String,

	/// The line, from one.
	pub Line: usize,

	/// The function that contains it, or the file itself.
	pub Owner: String,

	/// `Str`, `Int`, `Float`, `Bool`, `Char` or `Byte`.
	pub Kind: String,

	/// The value: an unescaped string or char, the base-10 digits of an
	/// integer or float, or the decimal text of a boolean or byte.
	pub Value: String,
}
