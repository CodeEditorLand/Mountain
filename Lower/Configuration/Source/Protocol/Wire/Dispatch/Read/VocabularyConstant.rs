//! # Protocol::Wire::Dispatch::Read::VocabularyConstant: the wire a vocabulary constant resolves to.

/// The wire a `Store::Foundation::Vocabulary::IPC::<Category>::<Name>::Const`
/// path resolves to.
pub(crate) fn Fn(
	Path: &syn::Path,

	Vocabulary: &BBTreeMap<String, String>,
) -> Option<String> {
	let Segments: Vec<String> =
		Path.segments.iter().map(|Each| Each.ident.to_string()).collect();

	if Segments.len() < 6 {
		return None;
	}

	if Segments[0] != "Store"
		|| Segments[1] != "Foundation"
		|| Segments[2] != "Vocabulary"
		|| Segments[3] != "IPC"
	{
		return None;
	}

	let Tail = &Segments[4..];

	if Tail.last().map(String::as_str) != Some("Const") {
		return None;
	}

	Vocabulary
		.get(&Tail[..Tail.len() - 1].join("::"))
		.filter(|Wire| Wire.contains(':') && !Wire.contains(' '))
		.cloned()
}

use bbtree::unsync::BBTreeMap;
