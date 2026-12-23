//! # LibraryMountain::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId: extension to language identifier
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> String`: maps the file extension case-sensitively:
//!   `js`/`mjs`/`cjs` to `javascript`, `ts`/`mts`/`cts` to `typescript`, `jsx`
//!   to `javascriptreact`, `tsx` to `typescriptreact`, `rs` to `rust`, `md` to
//!   `markdown`, `json` to `json`, `html` to `html`, `css` to `css`.
//! - Refuses an unknown or missing extension with `"plaintext"` (mechanism:
//!   `Compositional::Lookup!` fallback).
//! - `SURFACE`: `VSCode/workbench/services/languageDetection/browser/
//!   languageDetectionWorkerServiceImpl/LanguageDetectionService/getLanguageId`
//!   (upstream counterpart: `vs/workbench/services/languageDetection/browser/
//!   languageDetectionWorkerServiceImpl.ts` `LanguageDetectionService.
//!   getLanguageId`).
//!
//! ## Limits
//!
//! - Does not inspect file contents or shebang lines.
//! - Matching is lowercase-only; uppercase extensions fall back to
//!   `"plaintext"`.

use std::{ffi::OsStr, path::Path};

/// Surface id of this module in the `VSCode/<module-path>/<Symbol>/<member>`
/// grammar.
pub const SURFACE:&str =
	"VSCode/workbench/services/languageDetection/browser/languageDetectionWorkerServiceImpl/LanguageDetectionService/getLanguageId";

/// Infers a language identifier string from the extension of a file path.
pub fn Fn(Path:&Path) -> String {
	Compositional::Lookup! {
		Match: Path.extension().and_then(OsStr::to_str),

		Rows: {
			Some("js") | Some("mjs") | Some("cjs") => "javascript",

			Some("ts") | Some("mts") | Some("cts") => "typescript",

			Some("jsx") => "javascriptreact",

			Some("tsx") => "typescriptreact",

			Some("rs") => "rust",

			Some("md") => "markdown",

			Some("json") => "json",

			Some("html") => "html",

			Some("css") => "css",
		},

		Fallback: "plaintext",
	}
	.to_string()
}
