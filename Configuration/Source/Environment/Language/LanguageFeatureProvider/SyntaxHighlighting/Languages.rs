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
//!   canonical VS Code language ids to `Language`.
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

	match Canonical {
		"rust" => Some(Language::Rust),

		"javascript" | "javascriptreact" => Some(Language::JavaScript),

		"typescript" | "typescriptreact" => Some(Language::TypeScript),

		"json" | "jsonl" => Some(Language::JSON),

		"jsonc" => Some(Language::JSONC),

		"python" => Some(Language::Python),

		"c" => Some(Language::C),

		"cpp" => Some(Language::Cpp),

		"csharp" => Some(Language::CSharp),

		"java" => Some(Language::Java),

		"go" => Some(Language::Go),

		"shellscript" => Some(Language::Shell),

		"yaml" => Some(Language::YAML),

		"toml" => Some(Language::TOML),

		"css" => Some(Language::CSS),

		"scss" => Some(Language::Scss),

		"less" => Some(Language::Less),

		"html" => Some(Language::HTML),

		"xml" | "xsl" => Some(Language::XML),

		"markdown" => Some(Language::Markdown),

		"sql" => Some(Language::SQL),

		_ => None,
	}
}
