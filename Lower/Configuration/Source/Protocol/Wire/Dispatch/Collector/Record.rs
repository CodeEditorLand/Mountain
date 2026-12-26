//! # Protocol::Wire::Dispatch::Collector::Record: keep the larger channel set.

impl Struct<'_> {

	/// Keep `Names` when it is larger than the set already recorded.
	pub(crate) fn Record(&mut self, Names:BBTreeSet<String>) {
		match Names.len() > self.Names.len() {
			true => self.Names = Names,

			false => {},
		}
	}
}

use bbtree::unsync::BBTreeSet;

use super::Struct::Struct;
