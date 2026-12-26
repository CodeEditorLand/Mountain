//! # LibraryMountain::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId::Test: unit tests
//!
//! ## Contract
//!
//! - Asserts the extension-to-language map, case-insensitive extension matching
//!   (`file.RS` -> `rust`, as VS Code's language registry lowercases the
//!   filename before guessing) and the `"plaintext"` fallback.
//!
//! ## Limits
//!
//! - Pure extension map tests; no language registry or file content.

/// Known extensions map to their language identifiers.
#[test]
fn KnownExtensions() {
	for (Path, Expected) in [
		("a.js", "javascript"),
		("a.mjs", "javascript"),
		("a.cjs", "javascript"),
		("a.ts", "typescript"),
		("a.mts", "typescript"),
		("a.cts", "typescript"),
		("a.jsx", "javascriptreact"),
		("a.tsx", "typescriptreact"),
		("a.rs", "rust"),
		("README.md", "markdown"),
		("package.json", "json"),
		("index.html", "html"),
		("style.css", "css"),
	] {
		assert_eq!(Fn(Path::new(Path)), Expected, "{Path}");
	}
}

/// Extension matching is case-insensitive and uses the last extension.
#[test]
fn CaseInsensitiveAndMultiDot() {
	assert_eq!(Fn(Path::new("src/main.RS")), "rust");

	assert_eq!(Fn(Path::new("Component.TSX")), "typescriptreact");

	assert_eq!(Fn(Path::new("archive.d.ts")), "typescript");

	assert_eq!(Fn(Path::new("file.JsOn")), "json");
}

/// Missing or unknown extensions fall back to `"plaintext"`.
#[test]
fn UnknownExtensionsFallBackToPlaintext() {
	assert_eq!(Fn(Path::new("Makefile")), "plaintext");

	assert_eq!(Fn(Path::new("src/unknown.xyz")), "plaintext");

	assert_eq!(Fn(Path::new("")), "plaintext");

	assert_eq!(Fn(Path::new("trailing.")), "plaintext");
}

use std::path::Path;

use super::Fn;
