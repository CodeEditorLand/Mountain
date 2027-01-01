//! # Protocol::Delegation::Stat::Found::Struct: the segment names a walk collects.

/// The segment names a walk collects.
pub(crate) struct StatFound {

	pub(crate) Found:BBTreeSet<String>,
}

use bbtree::unsync::BBTreeSet;
