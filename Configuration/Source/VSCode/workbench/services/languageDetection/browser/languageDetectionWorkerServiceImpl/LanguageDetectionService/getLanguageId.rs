//! # LibraryMountain::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId: extension to language identifier
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> String`: maps a file path to a language identifier using VS
//!   Code's built-in language registry rules
//!   (`vs/editor/common/services/languagesAssociations.ts`): the filename is
//!   lowercased, an exact registered filename (`dockerfile`, `makefile`,
//!   `.env`, ...) wins, otherwise the longest matching `filenamePatterns` glob
//!   wins, otherwise the longest registered extension suffix matches
//!   (`foo.agent.md` -> `chatagent`, `file.RS` -> `rust`, `archive.d.ts` ->
//!   `typescript`). Equal-length ties keep the last registered association.
//! - The extension, filename, filename-pattern, alias and language-id tables
//!   are the generated typed projection
//!   `Configuration/Generated/Fact/LanguageAssociations.rs` derived from the
//!   Rest contribution fact plus the authored supplemental manifest; no table
//!   is hand-maintained in this module.
//! - Refuses an unknown or missing association with `"plaintext"` (Land's
//!   existing fallback; VS Code's `LanguageDetectionService.getLanguageId`
//!   returns `undefined` and the language service later falls back to
//!   `plaintext`).
//! - `Surface::Const`: `VSCode/workbench/services/languageDetection/browser/
//!   languageDetectionWorkerServiceImpl/LanguageDetectionService/getLanguageId`
//!   (upstream counterpart: `vs/workbench/services/languageDetection/browser/
//!   languageDetectionWorkerServiceImpl.ts` `LanguageDetectionService.
//!   getLanguageId`).
//!
//! ## Limits
//!
//! - Does not inspect file contents, shebang lines or first-line patterns.
//! - Built-in and supplemental contributions only: languages registered at
//!   runtime by installed extensions are resolved by
//!   `Environment::Language::LanguageFeatureProvider::State::LanguageIDForPath`
//!   over the scanned extension snapshot; an already-registered language id
//!   passed as the argument is not echoed back.

/// Infers a language identifier string from a file path.
pub fn Fn(Path: &Path) -> String {
	let Some(Filename) = Path.file_name().and_then(OsStr::to_str) else {
		return "plaintext".to_string();
	};

	let LowerFilename = Filename.to_ascii_lowercase();

	let LowerPath =
		Spatial::Path::Slash::Fn(&Path.to_string_lossy()).to_ascii_lowercase();

	let mut Selection = Resolve::Selection::New(&LowerFilename, &LowerPath);

	Resolve::Offer_Builtin(&mut Selection);

	Selection.Resolve().unwrap_or_else(|| "plaintext".to_string())
}

/// Surface id constant.
#[path = "getLanguageId/Surface.rs"]
pub mod Surface;

/// Shared association matcher over the generated built-in tables and scanned
/// extension contributions.
#[path = "getLanguageId/Resolve.rs"]
pub(crate) mod Resolve;

#[cfg(test)]
#[path = "getLanguageId/Test.rs"]
mod Test;

use std::{ffi::OsStr, path::Path};
