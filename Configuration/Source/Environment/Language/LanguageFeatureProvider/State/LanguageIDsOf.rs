//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::State::LanguageIDsOf: returns known language ids from one scanned-extension collection: builtin baseline plus `contributes.languages[].id`, sorted

/// Returns the known language ids from one scanned-extension collection: the
/// builtin baseline plus every `contributes.languages[].id`, sorted and
/// deduplicated. Reads the borrowed scanned-extension snapshot through `scan`
/// (no extension description is cloned).
pub(crate) fn Fn(
	Scanned:&crate::ApplicationState::State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow,
) -> Vec<String> {
	let mut Languages: Vec<String> =
		BuiltinLanguageIDs.iter().map(|Text| (*Text).to_string()).collect();

	let _ = Scanned.ScannedExtensions.scan::<String, ()>(.., |_, Extension| {
		if let Some(Contributed) = Extension
			.Contributes
			.as_ref()
			.and_then(|Contributes| Contributes.get("languages"))
			.and_then(Value::as_array)
		{
			for Entry in Contributed {
				if let Some(ID) = Entry.get("id").and_then(Value::as_str) {
					Languages.push(ID.to_string());
				}
			}
		}

		std::ops::ControlFlow::Continue(())
	});

	Languages.sort();

	Languages.dedup();

	Languages
}

use serde_json::Value;

use super::BuiltinLanguageIDs::Const as BuiltinLanguageIDs;
