//! # LibraryMountain::IPC::ReactorConformance::VSCode::LanguageDetection: VS Code built-in language-association oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::LanguageDetection`.
//! - Exercises Mountain's public
//!   `VSCode::workbench::services::languageDetection::browser::
//!   languageDetectionWorkerServiceImpl::LanguageDetectionService::
//!   getLanguageId::Fn` against expectations derived from the vendored built-in
//!   language contributions under `Dependency/Microsoft/Dependency/
//!   Editor/extensions/*/package.json` (`contributes.languages[].extensions`
//!   and `.filenames`) and `vs/editor/common/services/
//!   languagesAssociations.ts` (lowercased path at :164, exact filename match
//!   at :201-205/:227-230, longest extension suffix at :217-224), cited per
//!   check.
//!
//! ## Limits
//!
//! - Built-in associations only: runtime-registered languages,
//!   `filenamePatterns` globs, first-line/shebang detection and file content
//!   are not consulted by the helper and are not asserted.
//! - The `"plaintext"` fallback is Land's documented return for an unknown
//!   association; VS Code's `getLanguageIds` yields `unknown` and the language
//!   service falls back to `plaintext`.
//! - Checks pass relative paths with `/`; `Path::file_name` resolves the
//!   basename on every platform.

use std::path::Path;

use Reactor::Conformance::{Check, Suite};

use crate::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId::Fn as GetLanguageId;

use super::Check::Fn as Verify;

/// Builds the `VSCode::LanguageDetection` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::LanguageDetection";

	let Surface = "VSCode::LanguageDetection::getLanguageId";

	let mut Checks:Vec<Check> = Vec::new();

	// Oracle: vendored built-in `extensions` associations:
	// `extensions/javascript/package.json` (javascript: .js/.mjs/.cjs;
	// javascriptreact: .jsx), `extensions/typescript-basics/package.json`:
	// 25-44 (typescript: .ts/.cts/.mts; typescriptreact: .tsx),
	// `extensions/rust/package.json` (.rs), `extensions/markdown-basics/
	// package.json` (.md), `extensions/json/package.json` (.json),
	// `extensions/html/package.json` (.html), `extensions/css/package.json`
	// (.css), `extensions/python/package.json` (.py), `extensions/go/
	// package.json` (.go), `extensions/csharp/package.json` (.cs),
	// `extensions/cpp/package.json` (.cpp), `extensions/yaml/package.json`
	// (.yaml/.yml), `extensions/sql/package.json` (.sql) and
	// `extensions/shellscript/package.json`:29-58 (.sh).
	Checks.push(Verify(
		"built-in-extension-associations",
		Surface,
		Family,
		|| {
			for (Path, Expected) in [
				("a.js", "javascript"),
				("a.mjs", "javascript"),
				("a.cjs", "javascript"),
				("a.jsx", "javascriptreact"),
				("a.ts", "typescript"),
				("a.mts", "typescript"),
				("a.cts", "typescript"),
				("a.tsx", "typescriptreact"),
				("main.rs", "rust"),
				("README.md", "markdown"),
				("package.json", "json"),
				("index.html", "html"),
				("style.css", "css"),
				("main.py", "python"),
				("main.go", "go"),
				("Program.cs", "csharp"),
				("main.cpp", "cpp"),
				("config.yaml", "yaml"),
				("config.yml", "yaml"),
				("query.sql", "sql"),
				("run.sh", "shellscript"),
			] {
				assert_eq!(GetLanguageId(Path::new(Path)), Expected, "{Path}");
			}
		},
	));

	// Oracle: exact filename associations win over extension suffixes
	// (languagesAssociations.ts:201-205, :227-230) and the longest extension
	// suffix wins (:217-224): `extensions/typescript-basics/package.json`:
	// 46-50 (`tsconfig.json`, `jsconfig.json` -> jsonc),
	// `extensions/make/package.json`:27-32 (`Makefile` -> makefile),
	// `extensions/docker/package.json`:22-25 (`Dockerfile` -> dockerfile),
	// `extensions/dotenv/package.json`:18-26 (`.env` -> dotenv),
	// `extensions/prompt-basics/package.json`:43-50 (`.agent.md` -> chatagent,
	// longer than `.md`), `extensions/shellscript/package.json`:32
	// (`.bashrc` -> shellscript) and `extensions/typescript-basics/
	// package.json`:25-29 (`.ts` -> typescript for `archive.d.ts`; no `.d.ts`
	// association is registered).
	Checks.push(Verify(
		"built-in-filename-and-longest-suffix-associations",
		Surface,
		Family,
		|| {
			for (Path, Expected) in [
				("tsconfig.json", "jsonc"),
				("jsconfig.json", "jsonc"),
				("deploy/Makefile", "makefile"),
				("Makefile", "makefile"),
				("Dockerfile", "dockerfile"),
				("project/.env", "dotenv"),
				("notes.agent.md", "chatagent"),
				("plain.md", "markdown"),
				("archive.d.ts", "typescript"),
				("my.bashrc", "shellscript"),
			] {
				assert_eq!(GetLanguageId(Path::new(Path)), Expected, "{Path}");
			}
		},
	));

	// Oracle: languagesAssociations.ts:164 lowercases the path before
	// matching (`file.RS` -> rust, `Component.TSX` -> typescriptreact,
	// `file.JsOn` -> json); unknown or missing associations fall back to
	// `plaintext` (Land's documented fallback; VS Code's language service
	// substitutes `plaintext` for an `unknown` guess).
	Checks.push(Verify(
		"case-normalized-and-unknown-associations",
		Surface,
		Family,
		|| {
			for (Path, Expected) in [
				("src/main.RS", "rust"),
				("Component.TSX", "typescriptreact"),
				("file.JsOn", "json"),
				("Makefile.bak", "plaintext"),
				("src/unknown", "plaintext"),
				("src/unknown.xyz", "plaintext"),
				("", "plaintext"),
				("trailing.", "plaintext"),
			] {
				assert_eq!(GetLanguageId(Path::new(Path)), Expected, "{Path}");
			}
		},
	));

	Suite::new("VSCode::LanguageDetection", Family, Checks)
}
