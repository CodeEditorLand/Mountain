//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::OverrideIdentifiers: language override keys
//!
//! ## Contract
//!
//! - `Fn(<Key>) -> Option<Vec<String>>`: returns the language identifiers of a
//!   `[<lang>]` override key when the key matches vanilla
//!   `OVERRIDE_PROPERTY_REGEX`; otherwise `None`.
//!
//! ## Limits
//!
//! - Trims identifiers and deduplicates them; an empty or malformed key yields
//!   `None`.

/// Returns the language identifiers of a `[<lang>]` override key when the key
/// matches vanilla `OVERRIDE_PROPERTY_REGEX`; otherwise `None`.
pub(in super::super) fn Fn(Key:&str) -> Option<Vec<String>> {
	let mut Rest = Key;

	let mut Identifiers:Vec<String> = Vec::new();

	while !Rest.is_empty() {
		let Inner = match Rest.strip_prefix('[') {
			Some(Inner) => Inner,

			None => return None,
		};

		let End = match Inner.find(']') {
			Some(End) => End,

			None => return None,
		};

		let Identifier = Inner[..End].trim();

		if !Identifier.is_empty()
			&& !Identifiers.iter().any(|Each| Each == Identifier)
		{
			Identifiers.push(Identifier.to_string());
		}

		Rest = &Inner[End + 1..];
	}

	if Identifiers.is_empty() { None } else { Some(Identifiers) }
}
