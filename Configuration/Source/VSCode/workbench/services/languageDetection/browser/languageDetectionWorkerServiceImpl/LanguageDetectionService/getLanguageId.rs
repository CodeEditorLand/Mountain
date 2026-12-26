//! # LibraryMountain::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId: extension to language identifier
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> String`: maps the file extension case-insensitively (like
//!   VS Code's language registry, which lowercases the filename before
//!   extension matching): `js`/`mjs`/`cjs` to `javascript`, `ts`/`mts`/`cts` to
//!   `typescript`, `jsx` to `javascriptreact`, `tsx` to `typescriptreact`, `rs`
//!   to `rust`, `md` to `markdown`, `json` to `json`, `html` to `html`, `css`
//!   to `css`.
//! - Refuses an unknown or missing extension with `"plaintext"` (mechanism:
//!   `Compositional::Lookup!` fallback).
//! - `Surface::Const`: `VSCode/workbench/services/languageDetection/browser/
//!   languageDetectionWorkerServiceImpl/LanguageDetectionService/getLanguageId`
//!   (upstream counterpart: `vs/workbench/services/languageDetection/browser/
//!   languageDetectionWorkerServiceImpl.ts` `LanguageDetectionService.
//!   getLanguageId`).
//!
//! ## Limits
//!
//! - Does not inspect file contents or shebang lines.
//! - Recognises only the fixed extension table below, not the full built-in
//!   language registry, and does not echo an already-registered language id
//!   passed as the argument.

/// Infers a language identifier string from the extension of a file path.
pub fn Fn(Path:&Path) -> String {
	let Extension =
		Path.extension().and_then(OsStr::to_str).map(str::to_ascii_lowercase);

	Compositional::Lookup! {
		Match: Extension.as_deref(),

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

/// Surface id constant.
#[path = "getLanguageId/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "getLanguageId/Test.rs"]
mod Test;

use std::{ffi::OsStr, path::Path};
