//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::State::LanguageIDForPath: VS Code language-id resolution for a file path
//!
//! ## Contract
//!
//! - `Fn(Scanned, Path) -> String` resolves the language identifier for a file
//!   path the way VS Code's `getLanguageIds(resource)`
//!   (`vs/editor/common/services/languagesAssociations.ts`: lowercased path,
//!   exact filename match wins over the longest `filenamePatterns` glob, which
//!   wins over the longest extension suffix) does, using one shared
//!   `getLanguageId::Resolve::Selection` over the generated built-in tables
//!   (`Configuration/Generated/Fact/LanguageAssociations.rs`) and the
//!   `contributes.languages[].filenames` / `.filenamePatterns` / `.extensions`
//!   associations of every scanned extension (built-in and installed).
//! - Registration order: generated built-in/supplemental rows first in their
//!   canonical order, then scanned extensions in ascending extension-id order
//!   with each language's lists in manifest order. Equal-length pattern or
//!   extension ties and duplicate exact filenames keep the last association in
//!   that order (VS Code: the last registered association wins); an exact
//!   filename from any registration wins over every pattern or extension.
//!   The scanned contribution lists are offered through the one shared
//!   `getLanguageId::Resolve::Offer_Contribution` (extensions, filenames,
//!   filenamePatterns per contribution), the same owner that feeds the
//!   generated tables, so both registration sources share one matcher.
//! - Languages contributed by an installed extension are therefore recognized
//!   without a static table, and the association data stays owned by the
//!   generated projection plus the extension manifests.
//! - Returns `"plaintext"` when nothing matches.
//!
//! ## Limits
//!
//! - `firstLine` regexes and user-configured `files.associations` are not
//!   evaluated.
//! - Scanned extensions are read through one borrowed snapshot (`scan`); no
//!   extension description is cloned.
//! - Matching is ASCII case-insensitive, matching VS Code's `toLowerCase`
//!   handling of extension and filename associations for ASCII names.

use std::{ops::ControlFlow, path::Path};

use serde_json::Value;

use crate::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId::Resolve::{
	Offer_Builtin,
	Offer_Contribution,
	Selection,
};

/// Resolves the language id for `Path` from scanned extension language
/// contributions and the generated built-in VS Code tables.
pub(crate) fn Fn(
	Scanned:&crate::ApplicationState::State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow,

	Path:&Path,
) -> String {

	let Some(Filename) = Path.file_name().and_then(std::ffi::OsStr::to_str)

	else {
		return "plaintext".to_string();
	};

	let Lower = Filename.to_ascii_lowercase();

	let LowerPath =
		Hosted::Path::Slash::Fn(&Path.to_string_lossy()).to_ascii_lowercase();

	let mut Selection = Selection::New(&Lower, &LowerPath);

	Offer_Builtin(&mut Selection);

	Offer_Scanned(&mut Selection, Scanned);

	Selection.Resolve().unwrap_or_else(|| "plaintext".to_string())
}

/// Offers every scanned extension's `contributes.languages` associations to
/// `Selection` in ascending extension-id order.
fn Offer_Scanned(
	Selection:&mut Selection,

	Scanned:&crate::ApplicationState::State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow,
) {

	let _ = Scanned.ScannedExtensions.scan::<String, ()>(.., |_, Extension| {
		let Some(Entries) = Extension
			.Contributes
			.as_ref()
			.and_then(|Contributes| Contributes.get("languages"))
			.and_then(Value::as_array)

		else {
			return ControlFlow::Continue(());
		};

		for Entry in Entries {
			let Some(ID) = Entry.get("id").and_then(Value::as_str) else {
				continue;
			};

			let Extensions = String_List(Entry, "extensions");

			let Filenames = String_List(Entry, "filenames");

			let Patterns = String_List(Entry, "filenamePatterns");

			Offer_Contribution(
				Selection,

				ID,

				&Extensions,

				&Filenames,

				&Patterns,
			);
		}

		ControlFlow::Continue(())
	});
}

/// The string entries of `Field` on one `contributes.languages[]` value, in
/// manifest declaration order; a missing or non-array field yields an empty
/// list.
fn String_List(Value_:&Value, Field:&str) -> Vec<String> {

	Value_
		.get(Field)
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(Value::as_str)
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default()
}

#[cfg(test)]
#[path = "LanguageIDForPath/Test.rs"]
mod Test;
