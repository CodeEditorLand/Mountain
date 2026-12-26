//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Languages: language id normalization
//!
//! ## Contract
//!
//! - `LanguageOf(<id>)` trims and ASCII-lowercases the VS Code language id and
//!   maps supported ids and common aliases to a `Language`; an unknown or
//!   plaintext id returns `None` (the engine then emits one default token).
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
	Json,

	/// JSON with comments.
	Jsonc,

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
	Yaml,

	/// TOML.
	Toml,

	/// CSS.
	Css,

	/// SCSS.
	Scss,

	/// LESS.
	Less,

	/// HTML.
	Html,

	/// XML (including SVG, XSLT, plist).
	Xml,

	/// Markdown.
	Markdown,

	/// SQL.
	Sql,
}

/// Maps a VS Code language id (or alias) to a built-in lexer.
pub fn LanguageOf(ID:&str) -> Option<Language> {
	let Normalized = ID.trim().to_ascii_lowercase();

	match Normalized.as_str() {
		"rust" => Some(Language::Rust),

		"javascript" | "javascriptreact" | "jsx" | "js" | "mjs" | "cjs" => {
			Some(Language::JavaScript)
		},

		"typescript" | "typescriptreact" | "tsx" | "ts" => {
			Some(Language::TypeScript)
		},

		"json" | "jsonl" | "ndjson" => Some(Language::Json),

		"jsonc" => Some(Language::Jsonc),

		"python" | "py" => Some(Language::Python),

		"c" | "h" => Some(Language::C),

		"cpp" | "c++" | "cc" | "cxx" | "hpp" | "hh" | "hxx" => {
			Some(Language::Cpp)
		},

		"csharp" | "cs" | "c#" => Some(Language::CSharp),

		"java" => Some(Language::Java),

		"go" | "golang" => Some(Language::Go),

		"shellscript" | "shell" | "bash" | "sh" | "zsh" | "ksh" => {
			Some(Language::Shell)
		},

		"yaml" | "yml" => Some(Language::Yaml),

		"toml" => Some(Language::Toml),

		"css" => Some(Language::Css),

		"scss" => Some(Language::Scss),

		"less" => Some(Language::Less),

		"html" | "htm" | "xhtml" => Some(Language::Html),

		"xml" | "svg" | "xsl" | "xslt" | "plist" => Some(Language::Xml),

		"markdown" | "md" => Some(Language::Markdown),

		"sql" | "mysql" | "pgsql" | "plsql" | "sqlite" => Some(Language::Sql),

		_ => None,
	}
}
