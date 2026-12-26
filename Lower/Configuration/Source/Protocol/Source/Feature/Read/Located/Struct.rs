//! # Protocol::Source::Feature::Read::Located::Struct: the undeclared features a walk collects.

/// The undeclared features a walk collects, with their locations.
pub(crate) struct Struct<'a> {

	pub(crate) Declared:&'a BBTreeSet<String>,

	pub(crate) Source:&'a str,

	pub(crate) Out:&'a mut Vec<Row>,
}

use bbtree::unsync::BBTreeSet;

use crate::Protocol::Source::Feature::Contract::Struct::Struct as Row;
