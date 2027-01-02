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
//!   Editor/extensions/*/package.json` (`contributes.languages[].extensions`,
//!   `.filenames` and `.filenamePatterns`) projected through the generated
//!   typed tables, and `vs/editor/common/services/ languagesAssociations.ts`
//!   (lowercased path at :164, exact filename match at :201-205/:227-230,
//!   longest filename-pattern match at :207-215, longest extension suffix at
//!   :217-224, last registered wins at :196-199), cited per check.
//!
//! ## Limits
//!
//! - Built-in plus supplemental path associations only: runtime-registered
//!   languages, first-line/shebang detection and file content are not consulted
//!   by the helper and are not asserted; runtime extension resolution is
//!   covered by `LanguageIDForPath` unit tests.
//! - The `"plaintext"` fallback is Land's documented return for an unknown
//!   association; VS Code's `getLanguageIds` yields `unknown` and the language
//!   service falls back to `plaintext`.
//! - Checks pass relative paths with `/`; `Path::file_name` resolves the
//!   basename on every platform.

/// Builds the `VSCode::LanguageDetection` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::LanguageDetection";

	let Endpoint = "VSCode::LanguageDetection::getLanguageId";

	let mut Checks: Vec<Check> = Vec::new();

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
		Endpoint,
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
				assert_eq!(GetLanguageID(Path::new(Path)), Expected, "{Path}");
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
		Endpoint,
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
				assert_eq!(GetLanguageID(Path::new(Path)), Expected, "{Path}");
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
		Endpoint,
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
				assert_eq!(GetLanguageID(Path::new(Path)), Expected, "{Path}");
			}
		},
	));

	// Oracle: `languagesAssociations.ts`:207-215 (longest pattern match before
	// extension) and the generated `filenamePatterns` rows from the vendored
	// manifests (`docker`, `dotenv`, `typescript-basics`, `git-base`,
	// `groovy`, `prompt-basics`, `markdown-basics`, `docker-compose`); the
	// supplemental manifest contributes the marketplace-only TOML language
	// Land's built-in lexer recognizes.
	Checks.push(Verify(
		"built-in-filename-pattern-and-supplemental-associations",
		Endpoint,
		Family,
		|| {
			for (Path, Expected) in [
				("Dockerfile.dev", "dockerfile"),
				("Containerfile.prod", "dockerfile"),
				("project/.env.local", "dotenv"),
				("tsconfig.build.json", "jsonc"),
				("jsconfig.test.json", "jsonc"),
				("compose.yml", "dockercompose"),
				("compose.override.yaml", "dockercompose"),
				("docker-compose.dev.yml", "dockercompose"),
				("Jenkinsfile.prod", "groovy"),
				(".github/agents/reviewer.md", "chatagent"),
				("repo/.github/agents/reviewer.md", "chatagent"),
				("repo/.claude/rules/style.md", "instructions"),
				("repo/.cursor/rules/style.mdc", "markdown"),
				("repo/.git/config", "properties"),
				("repo/rebase-merge/done", "git-rebase"),
				("repo/.github/hooks/pre-commit.json", "jsonc"),
				("Cargo.toml", "toml"),
			] {
				assert_eq!(GetLanguageID(Path::new(Path)), Expected, "{Path}");
			}
		},
	));

	// Oracle: the generated typed projection is the single owner of the
	// built-in association tables; counts, ordering and representative rows
	// must match the vendored manifest projection (342 distinct built-in
	// extensions plus the supplemental `.toml` row, 71 exact filenames and 26
	// filename patterns).
	Checks.push(Verify(
		"generated-language-association-tables",
		Endpoint,
		Family,
		|| {
			use crate::Generated_Fact_LanguageAssociations as Tables;

			assert_eq!(Tables::COUNTS.Extensions, Tables::EXTENSIONS.len());

			assert_eq!(Tables::COUNTS.Filenames, Tables::FILENAMES.len());

			assert_eq!(
				Tables::COUNTS.FilenamePatterns,
				Tables::FILENAME_PATTERNS.len()
			);

			assert_eq!(Tables::COUNTS.Aliases, Tables::ALIASES.len());

			assert_eq!(Tables::COUNTS.Languages, Tables::LANGUAGE_IDS.len());

			assert_eq!(Tables::COUNTS.Extensions, 343);

			assert_eq!(Tables::COUNTS.Filenames, 71);

			assert_eq!(Tables::COUNTS.FilenamePatterns, 26);

			assert!(
				Tables::ALIASES
					.windows(2)
					.all(|Pair| { Pair[0].Alias < Pair[1].Alias })
			);

			assert!(
				Tables::LANGUAGE_IDS
					.windows(2)
					.all(|Pair| { Pair[0] < Pair[1] })
			);

			assert!(Tables::LANGUAGE_IDS.contains(&"plaintext"));

			assert!(Tables::LANGUAGE_IDS.contains(&"toml"));

			assert!(Tables::EXTENSIONS.iter().any(|Row| {
				Row.Extension == ".toml" && Row.Language == "toml"
			}));

			assert!(Tables::FILENAMES.iter().any(|Row| {
				Row.Filename == "tsconfig.json" && Row.Language == "jsonc"
			}));

			assert!(Tables::FILENAME_PATTERNS.iter().any(|Row| {
				Row.Pattern == "tsconfig.*.json"
					&& Row.Language == "jsonc"
					&& !Row.OnPath
			}));
		},
	));

	Suite::new("VSCode::LanguageDetection", Family, Checks)
}

use std::path::Path;

use Reactor::Conformance::Check::Check;
use Reactor::Conformance::Suite::Suite;

use crate::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId::Fn as GetLanguageID;

use super::Check::Fn as Verify;
