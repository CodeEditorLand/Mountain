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

/// Built-in exact filenames and longest-suffix extensions match VS Code's
/// `languagesAssociations.ts` rules.
#[test]
fn BuiltInAssociations() {

	// Exact filename associations win over extension suffixes.
	assert_eq!(Fn(Path::new("Dockerfile")), "dockerfile");

	assert_eq!(Fn(Path::new("deploy/Makefile")), "makefile");

	assert_eq!(Fn(Path::new("project/.env")), "dotenv");

	assert_eq!(Fn(Path::new("Makefile.bak")), "plaintext");

	// Longest registered extension suffix wins.
	assert_eq!(Fn(Path::new("notes.agent.md")), "chatagent");

	assert_eq!(Fn(Path::new("plain.md")), "markdown");

	assert_eq!(Fn(Path::new("my.bashrc")), "shellscript");

	// Built-in language extensions beyond the previous short list.
	assert_eq!(Fn(Path::new("main.py")), "python");

	assert_eq!(Fn(Path::new("main.go")), "go");

	assert_eq!(Fn(Path::new("Program.cs")), "csharp");

	assert_eq!(Fn(Path::new("main.cpp")), "cpp");

	assert_eq!(Fn(Path::new("config.yaml")), "yaml");

	assert_eq!(Fn(Path::new("config.yml")), "yaml");

	assert_eq!(Fn(Path::new("query.sql")), "sql");

	assert_eq!(Fn(Path::new("run.sh")), "shellscript");
}

/// Missing or unknown extensions fall back to `"plaintext"`.
#[test]
fn UnknownExtensionsFallBackToPlaintext() {

	assert_eq!(Fn(Path::new("Makefile")), "makefile");

	assert_eq!(Fn(Path::new("src/unknown")), "plaintext");

	assert_eq!(Fn(Path::new("src/unknown.xyz")), "plaintext");

	assert_eq!(Fn(Path::new("")), "plaintext");

	assert_eq!(Fn(Path::new("trailing.")), "plaintext");
}

/// Generated `filenamePatterns` globs outrank extension suffixes (but not
/// exact filenames), path patterns match the normalized lowercased path, and
/// the supplemental marketplace-only TOML language is part of the generated
/// built-in tables.
#[test]
fn FilenamePatternsAndSupplementalLanguages() {

	assert_eq!(Fn(Path::new("Dockerfile.dev")), "dockerfile");

	assert_eq!(Fn(Path::new("Containerfile.prod")), "dockerfile");

	assert_eq!(Fn(Path::new("Dockerfile")), "dockerfile");

	assert_eq!(Fn(Path::new(".env.local")), "dotenv");

	assert_eq!(Fn(Path::new("tsconfig.build.json")), "jsonc");

	assert_eq!(Fn(Path::new("jsconfig.test.json")), "jsonc");

	assert_eq!(Fn(Path::new("compose.yml")), "dockercompose");

	assert_eq!(Fn(Path::new("compose.override.yaml")), "dockercompose");

	assert_eq!(Fn(Path::new("docker-compose.dev.yml")), "dockercompose");

	assert_eq!(Fn(Path::new("Jenkinsfile.prod")), "groovy");

	assert_eq!(Fn(Path::new(".github/agents/reviewer.md")), "chatagent");

	assert_eq!(Fn(Path::new("repo/.github/agents/reviewer.md")), "chatagent");

	assert_eq!(Fn(Path::new("repo/.claude/rules/style.md")), "instructions");

	assert_eq!(Fn(Path::new("repo/.cursor/rules/style.mdc")), "markdown");

	assert_eq!(Fn(Path::new("repo/.git/config")), "properties");

	assert_eq!(Fn(Path::new("repo/rebase-merge/done")), "git-rebase");

	assert_eq!(Fn(Path::new("repo/.github/hooks/pre-commit.json")), "jsonc");

	assert_eq!(Fn(Path::new("Cargo.toml")), "toml");
}

use std::path::Path;

use super::Fn;
