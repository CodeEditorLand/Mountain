//! # Protocol::Delegation::Stat::Found::Struct: the segment names a walk collects.

use bbtree::unsync::BBTreeSet;

/// The segment names a walk collects.
pub(crate) struct Struct {
	pub(crate) Found:BBTreeSet<String>,
}
