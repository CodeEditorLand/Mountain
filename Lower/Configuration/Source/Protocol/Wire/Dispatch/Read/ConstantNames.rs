//! # Protocol::Wire::Dispatch::Read::ConstantNames: resolve vocabulary-constant arms.

/// Add the wires of the
/// `Store::Foundation::Vocabulary::IPC::<Category>::<Name>::Const`
/// constants one pattern names, including every case of an or-pattern and
/// unwrapping parentheses.
pub(crate) fn Fn(
	Pattern: &syn::Pat,

	Names: &mut BBTreeSet<String>,

	Vocabulary: &BBTreeMap<String, String>,
) {
	match Pattern {
		syn::Pat::Path(Value) => {
			if let Some(Wire) = Vocabulary_Constant(&Value.path, Vocabulary) {
				Names.insert(Wire);
			}
		},

		syn::Pat::Or(Each) => {
			for Case in &Each.cases {
				Fn(Case, Names, Vocabulary);
			}
		},

		syn::Pat::Paren(Each) => Fn(&Each.pat, Names, Vocabulary),

		syn::Pat::Reference(Each) => Fn(&Each.pat, Names, Vocabulary),

		_ => {},
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::VocabularyConstant::Fn as Vocabulary_Constant;
