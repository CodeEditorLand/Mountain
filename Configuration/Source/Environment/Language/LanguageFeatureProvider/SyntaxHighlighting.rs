//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting: built-in deterministic lexer-based highlighting
//!
//! ## Contract
//!
//! - `Highlight(<Source>, <LanguageID>) ->
//!   SyntaxHighlighting::DTOSyntaxHighlighting` returns the
//!   `languages.computeFullSyntaxHighlighting` result: dense `Tokens` (`Length`
//!   in UTF-16 code units, `Foreground` index into `ColorMap`, `FontStyle`
//!   bitmask) that cover `Source` exactly and back to back, plus a fixed
//!   dark-plus `ColorMap`.
//! - `Theme::Scope` is a TextMate-style scope name emitted by every lexer;
//!   `Theme::StyleOf` maps a scope to a `(Foreground, FontStyle)` pair and
//!   `Theme::Resolve` resolves a scope name to its style by longest matching
//!   scope prefix, so the palette is a scope-to-colour mapping rather than
//!   per-lexer colours.
//! - `Sink::Sink` merges adjacent runs with the same style, so a token is a
//!   maximal same-style run and `ColorMap` indices stay stable across
//!   languages.
//! - `MUST` never panic on arbitrary Unicode or incomplete input: every lexer
//!   advances by whole UTF-8 characters, treats an unterminated string,
//!   comment, template or raw literal as extending to the end of its line or
//!   input, and emits every byte it consumes.
//! - `MUST` stay bounded: sources larger than `Limits::MAX_SOURCE_BYTES` are
//!   returned as one default-foreground token without tokenizing; token
//!   emission stops at `Limits::MAX_TOKENS` and the remaining source becomes
//!   one default-foreground tail token; template interpolation recursion is
//!   capped at `Limits::MAX_TEMPLATE_NESTING`.
//! - `MUST NOT` change the `SyntaxHighlighting::DTOSyntaxHighlighting`/
//!   `Token::SyntaxHighlightingToken` wire shape or font-style bit values.
//!
//! ## Limits
//!
//! - This is a deterministic pure-Rust lexer, not a TextMate grammar engine: no
//!   `.tmLanguage` grammar files are loaded, no `oniguruma` regex engine is
//!   linked, and the workspace lockfile contains neither `syntect` nor
//!   `tree-sitter` nor `vscode-textmate`. Token classification is lexical
//!   (comments, strings, escapes, numbers, keywords, built-in types, constants,
//!   operators, punctuation, declaration and call names, JS/TS regex literals
//!   and template interpolation, Markdown/markup structure), with identifier
//!   heuristics for PascalCase types and UPPER_CASE constants; it does not
//!   resolve symbols, parse ASTs or apply grammar injections.
//! - Supported language ids are resolved by `Languages::LanguageOf`: it trims
//!   and ASCII-lowercases the id, resolves canonical ids and aliases through
//!   the generated language-association table
//!   (`Configuration/Generated/Fact/LanguageAssociations.rs`: built-in manifest
//!   aliases, canonical ids and the authored supplemental aliases), then maps
//!   the canonical id through the generated `LanguageID` constants
//!   (`Common::Generated::IdentifierVocabulary`) into the local lexer-target
//!   `Languages::Language` enum (Rust, JavaScript, TypeScript, JSON, JSONC,
//!   Python, C, C++, C#, Java, Go, Shell, YAML, TOML, CSS, SCSS, LESS, HTML,
//!   XML, Markdown and SQL). Any other language id (including `plaintext`)
//!   returns one default-foreground token covering the whole source, which is
//!   the previous behaviour.
//! - JSX/TSX files use the JavaScript/TypeScript lexer; JSX tags and text are
//!   tokenized as operators/identifiers rather than as markup. HTML `<script>`
//!   bodies are lexed as JavaScript and `<style>` bodies as CSS; other embedded
//!   languages are not detected.
//! - Python f-string `{...}` fields and Rust format placeholders are lexed as
//!   string punctuation, not as nested expressions; JavaScript/TypeScript
//!   `${...}` template fields are recursively lexed as code up to the nesting
//!   cap. Markdown fenced code blocks are lexed with the matching language when
//!   its id is supported; inline Markdown emphasis/link parsing is single-line
//!   and non-nesting.
//! - CSS/SCSS/LESS share one lexer: SCSS/LESS additionally recognize `//` line
//!   comments, but mixin/function directives are not parsed. Selector versus
//!   declaration context is tracked by brace depth, so a nested rule inside an
//!   at-rule block (`@media { .card { ... } }`) is lexed in declaration
//!   context: its selector words are variable-coloured rather than
//!   tag/class-coloured, while properties and values stay correct.
//! - SQL keywords and built-in types are matched case-insensitively; quoted
//!   identifiers (`"..."` and backticks) are one variable-coloured token.
//! - YAML quoted mapping keys are string-coloured rather than property-
//!   coloured; block-scalar header comments stay inside the string token.
//! - No theme is read from configuration: the fixed dark-plus palette is
//!   returned in `ColorMap` and no semantic-token provider legend is involved.

/// Fixed lexer bounds.
pub mod Limits;

/// TextMate-style scopes and the scope-to-colour theme.
pub mod Theme;

/// Dense token sink with merging, UTF-16 lengths and the token budget.
pub mod Sink;

/// Character, identifier, whitespace and delimiter helpers shared by lexers.
pub mod Scan;

/// Language id normalization.
pub mod Languages;

/// Per-language keyword/type/constant tables and lexical feature flags.
pub mod CodeSpec;

/// C-like (Rust, JS/TS, C, C++, C#, Java, Go) and SQL lexer.
pub mod Code;

/// Python lexer.
pub mod Python;

/// POSIX shell lexer.
pub mod Shell;

/// JSON/JSONC lexer.
pub mod JSON;

/// YAML lexer.
pub mod YAML;

/// TOML lexer.
pub mod TOML;

/// CSS/SCSS/LESS lexer.
pub mod CSS;

/// HTML/XML markup lexer.
pub mod Markup;

/// Markdown lexer.
pub mod Markdown;

/// Entry point: validates bounds and dispatches to the language lexer.
pub mod Engine;

#[cfg(test)]
mod Test;

pub use Engine::Fn as Highlight;
