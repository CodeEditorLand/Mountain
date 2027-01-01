//! # LibraryMountain::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId::Test: unit tests
//!
//! ## Contract
//!
//! - Language detection is a rule contract over the generated association tables:
//!   exact filename associations outrank filename patterns, filename patterns
//!   outrank extension suffixes, the longest matching suffix wins, and matching
//!   is case-insensitive on the lowercased basename (VS Code's language
//!   registry rules).
//! - Unknown, missing and empty paths fall back to `plaintext` (absence is
//!   explicit, never a guessed language).
//! - Representative rows pin the rule precedence, not the generated table
//!   inventory; the table itself is owned by the generator.
//!
//! ## Limits
//!
//! - Pure association-rule tests; no language registry or file content.

/// Extension matching is case-insensitive and uses the last extension.
#[test]
fn CaseInsensitiveAndMultiDot() {

	assert_eq!(Fn(Path::new("src/main.RS")), "rust");

	assert_eq!(Fn(Path::new("Component.TSX")), "typescriptreact");

	assert_eq!(Fn(Path::new("archive.d.ts")), "typescript");

	assert_eq!(Fn(Path::new("file.JsOn")), "json");
}

/// Exact filename associations win over extension suffixes and patterns.
#[test]
fn ExactFilenameWinsOverPatternsAndExtensions() {

	assert_eq!(Fn(Path::new("Dockerfile")), "dockerfile");

	assert_eq!(Fn(Path::new("deploy/Makefile")), "makefile");

	assert_eq!(Fn(Path::new("project/.env")), "dotenv");

	// An exact name does not extend to unrelated suffixes.
	assert_eq!(Fn(Path::new("Makefile.bak")), "plaintext");
}

/// The longest registered extension suffix wins.
#[test]
fn LongestExtensionWins() {

	assert_eq!(Fn(Path::new("notes.agent.md")), "chatagent");

	assert_eq!(Fn(Path::new("plain.md")), "markdown");

	assert_eq!(Fn(Path::new("my.bashrc")), "shellscript");
}

/// Generated filename patterns outrank extension suffixes but not exact names.
#[test]
fn PatternsOutrankExtensions() {

	assert_eq!(Fn(Path::new("Dockerfile.dev")), "dockerfile");

	assert_eq!(Fn(Path::new(".env.local")), "dotenv");

	assert_eq!(Fn(Path::new("tsconfig.build.json")), "jsonc");

	assert_eq!(Fn(Path::new("compose.override.yaml")), "dockercompose");

	assert_eq!(Fn(Path::new(".github/agents/reviewer.md")), "chatagent");
}

/// Missing, empty and unknown extensions fall back to `plaintext`.
#[test]
fn UnknownExtensionsFallBackToPlaintext() {

	assert_eq!(Fn(Path::new("src/unknown")), "plaintext");

	assert_eq!(Fn(Path::new("src/unknown.xyz")), "plaintext");

	assert_eq!(Fn(Path::new("")), "plaintext");

	assert_eq!(Fn(Path::new("trailing.")), "plaintext");
}

use std::path::Path;

use super::Fn;
