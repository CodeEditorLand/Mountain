//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::State::LanguageIDForPath: VS Code language-id resolution for a file path
//!
//! ## Contract
//!
//! - `Fn(Scanned, Path) -> String` resolves the language identifier for a file
//!   path the way VS Code's `getLanguageIds(resource)`
//!   (`vs/editor/common/services/languagesAssociations.ts`: lowercased path,
//!   exact filename match wins over the longest extension suffix) does, using
//!   the `contributes.languages[].filenames` / `.extensions` associations of
//!   every scanned extension (built-in and installed). Languages contributed by
//!   an installed extension are therefore recognized without a static table,
//!   and the association data stays owned by the extension manifests.
//! - Association precedence inside the scanned table: an exact filename match
//!   wins over any extension suffix; among suffixes the longest wins; ties keep
//!   the last association in ascending extension-identifier order (VS Code: the
//!   last registered association wins).
//! - When no scanned extension contributes a matching association, the built-in
//!   VS Code association tables
//!   (`VSCode::workbench::services::languageDetection::browser::
//!   languageDetectionWorkerServiceImpl::LanguageDetectionService::
//!   getLanguageId::Fn`) are the baseline, then the supplemental table below
//!   covers languages Land's built-in lexers recognize while VS Code ships them
//!   only as marketplace extensions.
//! - Returns `"plaintext"` when nothing matches.
//!
//! ## Limits
//!
//! - `contributes.languages[].filenamePatterns` globs, `firstLine` regexes and
//!   user-configured `files.associations` are not evaluated.
//! - Scanned extensions are read through one borrowed snapshot (`scan`); no
//!   extension description is cloned.
//! - Matching is ASCII case-insensitive, matching VS Code's `toLowerCase`
//!   handling of extension and filename associations for ASCII names.

use std::{ops::ControlFlow, path::Path};

/// Languages Land's built-in lexers recognize that VS Code ships only as
/// marketplace extensions: lowercased filename suffix -> language id.
const SUPPLEMENTAL:[(&str, &str); 1] = [(".toml", "toml")];

/// Resolves the language id for `Path` from scanned extension language
/// contributions, with the built-in VS Code tables as baseline.
pub(crate) fn Fn(
	Scanned:&crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct,
	Path:&Path,
) -> String {
	let Some(Filename) = Path.file_name().and_then(std::ffi::OsStr::to_str)
	else {
		return "plaintext".to_string();
	};

	let Lower = Filename.to_ascii_lowercase();

	if let Some(ID) = From_Scanned(Scanned, &Lower) {
		return ID;
	}

	let Builtin = crate::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId::Fn(
		Path,
	);

	if Builtin != "plaintext" {
		return Builtin;
	}

	SUPPLEMENTAL
		.iter()
		.find(|(Suffix, _)| Lower.ends_with(Suffix))
		.map(|(_, ID)| (*ID).to_string())
		.unwrap_or_else(|| "plaintext".to_string())
}

/// Resolves one lowercased filename against every scanned extension's
/// `contributes.languages` associations.
fn From_Scanned(
	Scanned:&crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct,
	Lower:&str,
) -> Option<String> {
	let mut Exact:Option<String> = None;

	let mut Suffix:Option<(usize, String)> = None;

	let _ = Scanned.ScannedExtensions.scan::<String, ()>(.., |_, Extension| {
		let Some(Entries) = Extension
			.Contributes
			.as_ref()
			.and_then(|Contributes| Contributes.get("languages"))
			.and_then(serde_json::Value::as_array)
		else {
			return ControlFlow::Continue(());
		};

		for Entry in Entries {
			let Some(ID) = Entry.get("id").and_then(serde_json::Value::as_str)
			else {
				continue;
			};

			if let Some(Filenames) =
				Entry.get("filenames").and_then(serde_json::Value::as_array)
			{
				if Filenames
					.iter()
					.filter_map(serde_json::Value::as_str)
					.any(|Name| Name.eq_ignore_ascii_case(Lower))
				{
					Exact = Some(ID.to_string());
				}
			}

			if let Some(Extensions) =
				Entry.get("extensions").and_then(serde_json::Value::as_array)
			{
				for Extension in
					Extensions.iter().filter_map(serde_json::Value::as_str)
				{
					let Length = Extension.len();

					if Lower.ends_with(&Extension.to_ascii_lowercase())
						&& Suffix
							.as_ref()
							.map_or(true, |(Longest, _)| Length >= *Longest)
					{
						Suffix = Some((Length, ID.to_string()));
					}
				}
			}
		}

		ControlFlow::Continue(())
	});

	Exact.or_else(|| Suffix.map(|(_, ID)| ID))
}

#[cfg(test)]
#[path = "LanguageIDForPath/Test.rs"]
mod Test;
