//! # Protocol::Source::Literal::Collector::Struct: the literals a walk collects.

/// The literals a walk collects.
pub(crate) struct LiteralCollectorRow {
	pub(crate) Source: String,

	pub(crate) Owner: String,

	pub(crate) Out: Vec<Literal>,
}

use super::super::Struct::SourceLiteral as Literal;
