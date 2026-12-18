//! # Mountain::Environment::Utility::LanguageDetection
//!
//! ## What this is
//!
//! Infers a language identifier from a file path's extension (js/ts/jsx/tsx/
//! rs/md/json/html/css).
//!
//! ## What it refuses
//!
//! - Unknown or missing extensions: falls back to `"plaintext"`.

use std::{ffi::OsStr, path::Path};

/// Infers a language identifier string from the extension of a file path.
pub fn Fn(Path:&Path) -> String {
	Connective::Lookup! {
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
