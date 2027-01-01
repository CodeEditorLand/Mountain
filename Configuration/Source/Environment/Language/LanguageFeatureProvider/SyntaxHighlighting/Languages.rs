//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Languages: language id normalization
//!
//! ## Contract
//!
//! - `LanguageOf(<id>)` trims and ASCII-lowercases the VS Code language id,
//!   resolves it (or one of its aliases) to a canonical language id through the
//!   generated alias table (`Configuration/Generated/Fact/
//!   LanguageAssociations.rs`: built-in manifest aliases, canonical ids and the
//!   authored supplemental aliases), then maps the canonical id to a built-in
//!   `Language`; an unknown or plaintext id returns `None` (the engine then
//!   emits one default token).
//! - The alias data is derived from the Rest contribution fact and the
//!   supplemental manifest; this module owns only the lexer-target mapping from
//!   generated `LanguageID` constants
//!   (`Common::Generated::IdentifierVocabulary`) to `Language`.
//! - The set of `Some` ids is the exact supported-language contract documented
//!   on `SyntaxHighlighting`.

/// A language with a built-in lexer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {

	/// Rust.
	Rust,

	/// JavaScript (including JSX and `mjs`/`cjs`).
	JavaScript,

	/// TypeScript (including TSX).
	TypeScript,

	/// Strict JSON.
	JSON,

	/// JSON with comments.
	JSONC,

	/// Python.
	Python,

	/// C.
	C,

	/// C++.
	Cpp,

	/// C#.
	CSharp,

	/// Java.
	Java,

	/// Go.
	Go,

	/// POSIX shell / bash / zsh.
	Shell,

	/// YAML.
	YAML,

	/// TOML.
	TOML,

	/// CSS.
	CSS,

	/// SCSS.
	Scss,

	/// LESS.
	Less,

	/// HTML.
	HTML,

	/// XML (including SVG, XSLT, plist).
	XML,

	/// Markdown.
	Markdown,

	/// SQL.
	SQL,
}

/// Maps a VS Code language id (or alias) to a built-in lexer.
pub fn LanguageOf(ID:&str) -> Option<Language> {

	let Normalized = ID.trim().to_ascii_lowercase();

	let Aliases = crate::Generated_Fact_LanguageAssociations::ALIASES;

	let Canonical = Aliases
		.binary_search_by(|Row| Row.Alias.cmp(Normalized.as_str()))
		.ok()
		.map(|Index| Aliases[Index].Language)?;

	{
		let Eliminated:[(&str, Language); 25] = [
			(LanguageID::Rust.As_Str(), Language::Rust),

			(LanguageID::Javascript.As_Str(), Language::JavaScript),

			(LanguageID::Javascriptreact.As_Str(), Language::JavaScript),

			(LanguageID::Typescript.As_Str(), Language::TypeScript),

			(LanguageID::Typescriptreact.As_Str(), Language::TypeScript),

			(LanguageID::JSON.As_Str(), Language::JSON),

			(LanguageID::Jsonl.As_Str(), Language::JSON),

			(LanguageID::JSONC.As_Str(), Language::JSONC),

			(LanguageID::Python.As_Str(), Language::Python),

			(LanguageID::C.As_Str(), Language::C),

			(LanguageID::Cpp.As_Str(), Language::Cpp),

			(LanguageID::Csharp.As_Str(), Language::CSharp),

			(LanguageID::Java.As_Str(), Language::Java),

			(LanguageID::Go.As_Str(), Language::Go),

			(LanguageID::Shellscript.As_Str(), Language::Shell),

			(LanguageID::YAML.As_Str(), Language::YAML),

			(LanguageID::TOML.As_Str(), Language::TOML),

			(LanguageID::CSS.As_Str(), Language::CSS),

			(LanguageID::Scss.As_Str(), Language::Scss),

			(LanguageID::Less.As_Str(), Language::Less),

			(LanguageID::HTML.As_Str(), Language::HTML),

			(LanguageID::XML.As_Str(), Language::XML),

			(LanguageID::Xsl.As_Str(), Language::XML),

			(LanguageID::Markdown.As_Str(), Language::Markdown),

			(LanguageID::SQL.As_Str(), Language::SQL),
		];

		Eliminated
	}
	.iter()
	.find(|(ID, _)| *ID == Canonical)
	.map(|(_, Language)| *Language)
}

use Common::Generated::IdentifierVocabulary::LanguageID;
