//! # Protocol::Wire::Dispatch::Read::ChannelNames: add the names one arm pattern declares.

/// Add the `namespace:name` string literals and vocabulary-constant wires one
/// arm pattern names.
pub(crate) fn Fn(
	Pattern:&syn::Pat,

	Names:&mut BBTreeSet<String>,

	Vocabulary:&BBTreeMap<String, String>,
) {

	for Each in crate::Track::Syntax::Patterns::Fn(Pattern) {
		match Each.contains(':') && !Each.contains(' ') {
			true => {
				Names.insert(Each);
			},

			false => {},
		}
	}

	ConstantNames(Pattern, Names, Vocabulary);
}


use bbtree::unsync::BBTreeSet;

use super::ConstantNames::Fn as ConstantNames;

use bbtree::unsync::BBTreeMap;
