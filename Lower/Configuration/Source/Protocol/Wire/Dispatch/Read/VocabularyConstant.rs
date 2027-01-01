//! # Protocol::Wire::Dispatch::Read::VocabularyConstant: the wire a vocabulary constant resolves to.

/// The wire a `Store::Foundation::Vocabulary::IPC::<Name>` path resolves to.
pub(crate) fn Fn(
	Path: &syn::Path,

	Vocabulary: &BBTreeMap<String, String>,
) -> Option<String> {
	let Segments: Vec<String> =
		Path.segments.iter().map(|Each| Each.ident.to_string()).collect();

	if Segments.len() < 5 {
		return None;
	}

	if Segments[0] != "Store"
		|| Segments[1] != "Foundation"
		|| Segments[2] != "Vocabulary"
		|| Segments[3] != "IPC"
	{
		return None;
	}

	Vocabulary
		.get(&Segments[4..].join("::"))
		.filter(|Wire| Wire.contains(':') && !Wire.contains(' '))
		.cloned()
}

use bbtree::unsync::BBTreeMap;
