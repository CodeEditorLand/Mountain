//! # Protocol::Source::Priority::Struct: one method and its lane.

/// One method and its lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePriorityRow {
	/// The wire method.
	pub Method: String,

	/// The lane the arm returns, for example `High`, `Low` or `Normal`.
	pub Lane: String,
}
