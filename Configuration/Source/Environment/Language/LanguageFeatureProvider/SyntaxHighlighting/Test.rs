//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Test: tests
//!
//! Unit tests for the built-in deterministic lexer-based syntax highlighter.

use Common::LanguageFeature::DTO::SyntaxHighlighting;

use super::{
	Engine,
	Languages::{Language, LanguageOf},
	Limits::{MAX_SOURCE_BYTES, MAX_TOKENS},
	Sink::Sink as TokenSink,
	Theme::{self, Scope},
};

/// Asserts the dense-token contract: exact UTF-16 coverage, non-empty tokens,
/// in-range foreground indices and only defined font-style bits.
fn Dense(Source:&str, Result:&SyntaxHighlighting::DTOSyntaxHighlighting) {

	let Total:u64 =
		Result.Tokens.iter().map(|Each| u64::from(Each.Length)).sum();

	assert_eq!(
		Total,

		Source.encode_utf16().count() as u64,

		"tokens must cover source exactly: {Source:?}"
	);

	assert_eq!(Result.ColorMap.len(), Theme::ColorMap.len());

	for Each in &Result.Tokens {
		assert!(Each.Length > 0, "zero-length token in {Source:?}");

		assert!(
			(Each.Foreground as usize) < Result.ColorMap.len(),

			"foreground {} out of range for {Source:?}",

			Each.Foreground
		);

		assert_eq!(
			Each.FontStyle & !0x0F,

			0,

			"undefined font-style bits in {Source:?}"
		);
	}
}

/// Foreground and font style of the token containing the first occurrence of
/// `Needle` in `Source`.
fn ColorAt(
	Source:&str,

	Result:&SyntaxHighlighting::DTOSyntaxHighlighting,

	Needle:&str,
) -> (u32, u8) {

	let ByteOffset = Source
		.find(Needle)
		.unwrap_or_else(|| panic!("missing needle {Needle:?}"));

	let UTF16Offset = Source[..ByteOffset].encode_utf16().count() as u64;

	let mut Cursor = 0u64;

	for Each in &Result.Tokens {
		let Next = Cursor + u64::from(Each.Length);

		if UTF16Offset >= Cursor && UTF16Offset < Next {
			return (Each.Foreground, Each.FontStyle);
		}

		Cursor = Next;
	}

	panic!("offset {UTF16Offset} not covered for needle {Needle:?}");
}

/// Asserts the foreground of the token starting at `Needle`.
fn AssertColor(
	Source:&str,

	Result:&SyntaxHighlighting::DTOSyntaxHighlighting,

	Needle:&str,

	Expected:u32,
) {

	assert_eq!(
		ColorAt(Source, Result, Needle).0,

		Expected,

		"foreground for {Needle:?} in {Source:?}"
	);
}

/// Asserts the full style of the token starting at `Needle`.
fn AssertStyle(
	Source:&str,

	Result:&SyntaxHighlighting::DTOSyntaxHighlighting,

	Needle:&str,

	ExpectedForeground:u32,

	ExpectedFontStyle:u8,
) {

	assert_eq!(
		ColorAt(Source, Result, Needle),

		(ExpectedForeground, ExpectedFontStyle),

		"style for {Needle:?} in {Source:?}"
	);
}

/// Scopes resolve to colours by longest registered scope prefix.
#[test]
fn theme_resolves_scopes_by_longest_prefix() {

	assert_eq!(
		Theme::Resolve("keyword.control.rust"),

		Theme::StyleOf(Scope::KeywordControl)
	);

	assert_eq!(
		Theme::Resolve("entity.name.function.call.js"),

		Theme::StyleOf(Scope::FunctionCall)
	);

	assert_eq!(
		Theme::Resolve("comment.line.double-slash"),

		Theme::StyleOf(Scope::Comment)
	);

	assert_eq!(Theme::Resolve("unknown.scope"), Theme::StyleOf(Scope::Default));

	assert_eq!(
		Theme::StyleOf(Scope::Comment).Foreground,

		Theme::FOREGROUND_COMMENT
	);

	assert_eq!(
		Theme::StyleOf(Scope::Keyword).Foreground,

		Theme::FOREGROUND_KEYWORD
	);

	assert_eq!(Theme::StyleOf(Scope::Bold).FontStyle, 2);

	assert_eq!(Theme::StyleOf(Scope::Italic).FontStyle, 1);

	assert_eq!(Theme::StyleOf(Scope::Link).FontStyle, 4);

	assert_eq!(Theme::StyleOf(Scope::Strikethrough).FontStyle, 8);

	let Map = Theme::ColorMapOf();

	assert_eq!(Map.len(), 13);

	assert_eq!(Map[0], "#d4d4d4");
}

/// The token sink merges same-style runs and counts UTF-16 code units.
#[test]
fn token_sink_merges_and_counts_utf16() {

	let mut Sink = TokenSink::New();

	Sink.PushScope(Scope::Comment, "ab");

	Sink.PushScope(Scope::Comment, "cd");

	Sink.PushScope(Scope::Keyword, "😀");

	let Tokens = Sink.Finish("abcd😀");

	assert_eq!(Tokens.len(), 2);

	assert_eq!(Tokens[0].Length, 4);

	assert_eq!(Tokens[0].Foreground, Theme::FOREGROUND_COMMENT);

	assert_eq!(Tokens[1].Length, 2);

	assert_eq!(Tokens[1].Foreground, Theme::FOREGROUND_KEYWORD);
}

/// Language ids are trimmed, case-insensitive and alias-aware.
#[test]
fn language_ids_normalize_and_alias() {

	assert_eq!(LanguageOf(" TypeScript "), Some(Language::TypeScript));

	assert_eq!(LanguageOf("js"), Some(Language::JavaScript));

	assert_eq!(LanguageOf("ts"), Some(Language::TypeScript));

	assert_eq!(LanguageOf("py"), Some(Language::Python));

	assert_eq!(LanguageOf("shellscript"), Some(Language::Shell));

	assert_eq!(LanguageOf("yml"), Some(Language::YAML));

	assert_eq!(LanguageOf("svg"), Some(Language::XML));

	assert_eq!(LanguageOf("scss"), Some(Language::Scss));

	assert_eq!(LanguageOf("plaintext"), None);

	assert_eq!(LanguageOf("text"), None);

	assert_eq!(LanguageOf("klingon"), None);

	// Aliases and canonical ids come from the generated language-association
	// tables (manifest aliases plus the supplemental legacy alias rows).
	assert_eq!(LanguageOf("JavaScript JSX"), Some(Language::JavaScript));

	assert_eq!(LanguageOf("TypeScript React"), Some(Language::TypeScript));

	assert_eq!(LanguageOf("javascriptreact"), Some(Language::JavaScript));

	assert_eq!(LanguageOf("typescriptreact"), Some(Language::TypeScript));

	assert_eq!(LanguageOf("mjs"), Some(Language::JavaScript));

	assert_eq!(LanguageOf("cjs"), Some(Language::JavaScript));

	assert_eq!(LanguageOf("c++"), Some(Language::Cpp));

	assert_eq!(LanguageOf("hpp"), Some(Language::Cpp));

	assert_eq!(LanguageOf("cs"), Some(Language::CSharp));

	assert_eq!(LanguageOf("golang"), Some(Language::Go));

	assert_eq!(LanguageOf("shell"), Some(Language::Shell));

	assert_eq!(LanguageOf("TOML"), Some(Language::TOML));

	assert_eq!(LanguageOf("md"), Some(Language::Markdown));

	assert_eq!(LanguageOf("ndjson"), Some(Language::JSON));

	assert_eq!(LanguageOf("jsonl"), Some(Language::JSON));

	assert_eq!(LanguageOf("mysql"), Some(Language::SQL));

	assert_eq!(LanguageOf("h"), Some(Language::C));

	assert_eq!(LanguageOf("xsl"), Some(Language::XML));

	assert_eq!(LanguageOf("plist"), Some(Language::XML));

	assert_eq!(LanguageOf("latex"), None);
}

/// Every supported language produces at least one non-default token.
#[test]
fn every_supported_language_highlights() {

	for (ID, Sample) in [
		("rust", "fn main() {}"),

		("javascript", "const x = 1;"),

		("typescript", "const x: number = 1;"),

		("json", "{\"a\": 1}"),

		("jsonc", "{ // c\n \"a\": 1 }"),

		("python", "def f(): pass"),

		("c", "int main(void) { return 0; }"),

		("cpp", "class A {};"),

		("csharp", "public class A {}"),

		("java", "class A {}"),

		("go", "func main() {}"),

		("shellscript", "echo hi"),

		("yaml", "a: 1"),

		("toml", "a = 1"),

		("css", "a { color: red; }"),

		("scss", "a { // c\n color: red; }"),

		("less", "a { // c\n color: red; }"),

		("html", "<div class=\"a\">x</div>"),

		("xml", "<?xml version=\"1.0\"?><a/>"),

		("markdown", "# T"),

		("sql", "SELECT 1;"),
	] {
		let Result = Engine::Fn(Sample, ID);

		Dense(Sample, &Result);

		assert!(
			Result.Tokens.iter().any(|Each| {
				Each.Foreground != Theme::FOREGROUND_DEFAULT
					|| Each.FontStyle != 0
			}),

			"language {ID} produced only default tokens for {Sample:?}"
		);
	}
}

/// Rust keywords, types, declarations, macros, comments, strings, raw
/// strings, escapes, numbers and operators.
#[test]
fn rust_highlights_full_surface() {

	let Source = r##"// line comment
/* block /* nested */ comment */
fn main() {
    let amount: usize = 42;
    let text = "hi\n";
    let raw = r#"raw " text"#;
    println!("{}", amount);
}
"##;

	let Result = Engine::Fn(Source, "rust");

	Dense(Source, &Result);

	AssertColor(Source, &Result, "// line comment", 1);

	AssertColor(Source, &Result, "/* block", 1);

	AssertColor(Source, &Result, "fn", 2);

	AssertColor(Source, &Result, "main", 6);

	AssertColor(Source, &Result, "amount", 7);

	AssertColor(Source, &Result, "usize", 5);

	AssertColor(Source, &Result, "42", 4);

	AssertColor(Source, &Result, "\"hi", 3);

	AssertColor(Source, &Result, "\\n", 10);

	AssertColor(Source, &Result, "r#\"", 3);

	AssertColor(Source, &Result, "println", 6);

	let Numbers = "let r = 1..=10; let h = 0xFFu8; let f = 1.5e-3;";

	let NumberResult = Engine::Fn(Numbers, "rust");

	Dense(Numbers, &NumberResult);

	AssertColor(Numbers, &NumberResult, "1..=10", 4);

	AssertColor(Numbers, &NumberResult, "..=", 0);

	AssertColor(Numbers, &NumberResult, "10", 4);

	AssertColor(Numbers, &NumberResult, "0xFFu8", 4);

	AssertColor(Numbers, &NumberResult, "1.5e-3", 4);
}

/// JavaScript classes, calls, regex literals versus division, template
/// interpolation, escapes and numbers.
#[test]
fn javascript_highlights_regex_templates_and_classes() {

	let Source = r#"class Greeter extends Base {
  greet(who) {
    const pattern = /ab+c/gi;
    const ratio = total / count;
    return `Hello ${who.toUpperCase()}! \n`;
  }
}
"#;

	let Result = Engine::Fn(Source, "javascript");

	Dense(Source, &Result);

	AssertColor(Source, &Result, "class", 2);

	AssertColor(Source, &Result, "Greeter", 5);

	AssertColor(Source, &Result, "extends", 2);

	AssertColor(Source, &Result, "Base", 5);

	AssertColor(Source, &Result, "greet", 6);

	AssertColor(Source, &Result, "who", 7);

	AssertColor(Source, &Result, "pattern", 7);

	AssertColor(Source, &Result, "/ab+c/gi", 9);

	AssertColor(Source, &Result, "total", 7);

	AssertColor(Source, &Result, "/ count", 0);

	AssertColor(Source, &Result, "return", 2);

	AssertColor(Source, &Result, "`Hello ", 3);

	AssertColor(Source, &Result, "${", 0);

	AssertColor(Source, &Result, "who.toUpperCase", 7);

	AssertColor(Source, &Result, "toUpperCase", 6);

	AssertColor(Source, &Result, "\\n", 10);
}

/// Deeply nested template literals are bounded by the nesting cap and still
/// cover the source.
#[test]
fn deep_template_nesting_is_bounded_and_covered() {

	let Source = format!("{}x{}", "`${".repeat(60), "`}".repeat(60));

	let Result = Engine::Fn(&Source, "javascript");

	Dense(&Source, &Result);
}

/// JSON keys/values/constants and JSONC comments; strict JSON marks a stray
/// comment as invalid.
#[test]
fn json_highlights_keys_values_and_comments() {

	let Source = r#"{ "name": "land", "count": 3, "ok": true, "bad": null }"#;

	let Result = Engine::Fn(Source, "json");

	Dense(Source, &Result);

	AssertColor(Source, &Result, "\"name\"", 7);

	AssertColor(Source, &Result, "\"land\"", 3);

	AssertColor(Source, &Result, "\"count\"", 7);

	AssertColor(Source, &Result, "3", 4);

	AssertColor(Source, &Result, "\"ok\"", 7);

	AssertColor(Source, &Result, "true", 8);

	AssertColor(Source, &Result, "null", 8);

	let JSONC = "{ // note\n \"a\": 1 }";

	let JSONCResult = Engine::Fn(JSONC, "jsonc");

	Dense(JSONC, &JSONCResult);

	AssertColor(JSONC, &JSONCResult, "// note", 1);

	AssertColor(JSONC, &JSONCResult, "\"a\"", 7);

	AssertColor(JSONC, &JSONCResult, "1", 4);

	let Strict = "{ // note\n \"a\": 1 }";

	let StrictResult = Engine::Fn(Strict, "json");

	Dense(Strict, &StrictResult);

	AssertColor(Strict, &StrictResult, "// note", 11);
}

/// Python decorators, classes, docstrings, functions, f-strings, escapes and
/// comments.
#[test]
fn python_highlights_decorators_docstrings_and_fstrings() {

	let Source = r#"@dataclass
class Point:
    """Doc string."""
    def norm(self, scale=1.0):
        return f"len={scale:.2f}\n"  # comment
"#;

	let Result = Engine::Fn(Source, "python");

	Dense(Source, &Result);

	AssertColor(Source, &Result, "dataclass", 6);

	AssertColor(Source, &Result, "class Point", 2);

	AssertColor(Source, &Result, "Point", 5);

	AssertColor(Source, &Result, "\"\"\"Doc string.\"\"\"", 3);

	AssertColor(Source, &Result, "def", 2);

	AssertColor(Source, &Result, "norm", 6);

	AssertColor(Source, &Result, "self", 8);

	AssertColor(Source, &Result, "scale", 7);

	AssertColor(Source, &Result, "1.0", 4);

	AssertColor(Source, &Result, "return", 2);

	AssertColor(Source, &Result, "f\"len=", 3);

	AssertColor(Source, &Result, "\\n", 10);

	AssertColor(Source, &Result, "# comment", 1);
}

/// Shell shebang comments, quotes, variables, builtins, keywords and
/// numbers.
#[test]
fn shell_highlights_quotes_variables_and_comments() {

	let Source = r#"#!/bin/bash
name="Land"
echo "Hello $name ${HOME}" # done
if [ -f "$name" ]; then exit 0; fi
"#;

	let Result = Engine::Fn(Source, "shellscript");

	Dense(Source, &Result);

	AssertColor(Source, &Result, "#!/bin/bash", 1);

	AssertColor(Source, &Result, "name=", 7);

	AssertColor(Source, &Result, "\"Land\"", 3);

	AssertColor(Source, &Result, "echo", 6);

	AssertColor(Source, &Result, "$name", 7);

	AssertColor(Source, &Result, "${HOME}", 7);

	AssertColor(Source, &Result, "# done", 1);

	AssertColor(Source, &Result, "if", 2);

	AssertColor(Source, &Result, "then", 2);

	AssertColor(Source, &Result, "exit", 2);

	AssertColor(Source, &Result, "0", 4);

	AssertColor(Source, &Result, "fi", 2);
}

/// YAML keys, scalars, constants, anchors and block scalars.
#[test]
fn yaml_highlights_keys_block_scalars_and_anchors() {

	let Source = r#"# config
name: Land
count: 3
enabled: true
base: &default
script: |
  echo hi
  exit 0
next: 1
"#;

	let Result = Engine::Fn(Source, "yaml");

	Dense(Source, &Result);

	AssertColor(Source, &Result, "# config", 1);

	AssertColor(Source, &Result, "name", 7);

	AssertColor(Source, &Result, "Land", 3);

	AssertColor(Source, &Result, "count", 7);

	AssertColor(Source, &Result, "3", 4);

	AssertColor(Source, &Result, "enabled", 7);

	AssertColor(Source, &Result, "true", 8);

	AssertColor(Source, &Result, "base", 7);

	AssertColor(Source, &Result, "&default", 5);

	AssertColor(Source, &Result, "script", 7);

	AssertColor(Source, &Result, "echo hi", 3);

	AssertColor(Source, &Result, "next", 7);

	AssertColor(Source, &Result, "1", 4);
}

/// TOML tables, keys, strings, numbers, dates and constants.
#[test]
fn toml_highlights_tables_keys_and_dates() {

	let Source = r#"# app
[server]
host = "127.0.0.1"
port = 8080
started = 1979-05-27T07:32:00Z
enabled = true
"#;

	let Result = Engine::Fn(Source, "toml");

	Dense(Source, &Result);

	AssertColor(Source, &Result, "# app", 1);

	AssertColor(Source, &Result, "[server]", 5);

	AssertColor(Source, &Result, "host", 7);

	AssertColor(Source, &Result, "\"127.0.0.1\"", 3);

	AssertColor(Source, &Result, "port", 7);

	AssertColor(Source, &Result, "8080", 4);

	AssertColor(Source, &Result, "started", 7);

	AssertColor(Source, &Result, "1979-05-27T07:32:00Z", 4);

	AssertColor(Source, &Result, "enabled", 7);

	AssertColor(Source, &Result, "true", 8);
}

/// CSS selectors, properties, values, functions, numbers and hex colours.
#[test]
fn css_highlights_selectors_properties_and_colors() {

	let Source = r#"@import url("x.css");
.card > h2, #main {
  color: #ff8800;
  margin: -4px 0.5em;
  background: rgb(10, 20, 30);
}
"#;

	let Result = Engine::Fn(Source, "css");

	Dense(Source, &Result);

	AssertColor(Source, &Result, "@import", 2);

	AssertColor(Source, &Result, "url", 6);

	AssertColor(Source, &Result, "\"x.css\"", 3);

	AssertColor(Source, &Result, "card", 5);

	AssertColor(Source, &Result, "h2", 2);

	AssertColor(Source, &Result, "main", 8);

	AssertColor(Source, &Result, "color", 7);

	AssertColor(Source, &Result, "#ff8800", 4);

	AssertColor(Source, &Result, "margin", 7);

	AssertColor(Source, &Result, "-4px", 4);

	AssertColor(Source, &Result, "0.5em", 4);

	AssertColor(Source, &Result, "background", 7);

	AssertColor(Source, &Result, "rgb", 6);

	AssertColor(Source, &Result, "10", 4);
}

/// HTML tags, attributes, entities and embedded script/style bodies.
#[test]
fn html_highlights_tags_entities_and_embedded_languages() {

	let Source = r#"<!DOCTYPE html>
<div class="card" data-x=1>&amp; text</div>
<script>const x = /a+/g; // hi</script>
<style>.a { color: #fff; }</style>
"#;

	let Result = Engine::Fn(Source, "html");

	Dense(Source, &Result);

	AssertColor(Source, &Result, "<!DOCTYPE html>", 2);

	AssertColor(Source, &Result, "div", 2);

	AssertColor(Source, &Result, "class", 7);

	AssertColor(Source, &Result, "\"card\"", 3);

	AssertColor(Source, &Result, "data-x", 7);

	AssertColor(Source, &Result, "&amp;", 8);

	AssertColor(Source, &Result, "script", 2);

	AssertColor(Source, &Result, "const", 2);

	AssertColor(Source, &Result, "/a+/g", 9);

	AssertColor(Source, &Result, "// hi", 1);

	AssertColor(Source, &Result, "style", 2);

	AssertColor(Source, &Result, "color", 7);

	AssertColor(Source, &Result, "#fff", 4);
}

/// Markdown headings, emphasis, code spans, links, fences and list markers.
#[test]
fn markdown_highlights_structure_and_inline_marks() {

	let Source = "# Title\n\nSome **bold** and *italic* and `code` and [link](https://example.com) and ~~gone~~.\n\n```rust\nfn main() {}\n```\n\n- item\n";

	let Result = Engine::Fn(Source, "markdown");

	Dense(Source, &Result);

	AssertStyle(Source, &Result, "Title", 2, 2);

	AssertStyle(Source, &Result, "**bold**", 0, 2);

	AssertStyle(Source, &Result, "*italic*", 0, 1);

	AssertStyle(Source, &Result, "`code`", 3, 0);

	AssertStyle(Source, &Result, "link", 12, 4);

	AssertStyle(Source, &Result, "https://example.com", 12, 4);

	AssertStyle(Source, &Result, "~~gone~~", 0, 8);

	AssertColor(Source, &Result, "fn", 2);

	AssertColor(Source, &Result, "main", 6);

	AssertColor(Source, &Result, "- item", 2);
}

/// SQL is case-insensitive and handles quoted identifiers and doubled quotes.
#[test]
fn sql_is_case_insensitive_and_handles_quotes() {

	let Source = r#"SELECT id, "Name" FROM users WHERE name = 'O''Brien' -- note
AND n = 42;"#;

	let Result = Engine::Fn(Source, "sql");

	Dense(Source, &Result);

	AssertColor(Source, &Result, "SELECT", 2);

	AssertColor(Source, &Result, "id", 7);

	AssertColor(Source, &Result, "\"Name\"", 7);

	AssertColor(Source, &Result, "FROM", 2);

	AssertColor(Source, &Result, "users", 7);

	AssertColor(Source, &Result, "'O''Brien'", 3);

	AssertColor(Source, &Result, "-- note", 1);

	AssertColor(Source, &Result, "AND", 2);

	AssertColor(Source, &Result, "42", 4);
}

/// Unknown/plaintext languages and empty sources keep the previous fallback
/// contract; UTF-16 lengths count non-BMP characters as two.
#[test]
fn unknown_language_and_empty_source_fall_back() {

	for ID in ["plaintext", "text", "klingon", ""] {
		let Result = Engine::Fn("hello", ID);

		Dense("hello", &Result);

		assert_eq!(Result.Tokens.len(), 1);

		assert_eq!(Result.Tokens[0].Length, 5);

		assert_eq!(Result.Tokens[0].Foreground, 0);

		assert_eq!(Result.Tokens[0].FontStyle, 0);
	}

	let Empty = Engine::Fn("", "rust");

	Dense("", &Empty);

	assert!(Empty.Tokens.is_empty());

	let Emoji = Engine::Fn("😀", "plaintext");

	Dense("😀", &Emoji);

	assert_eq!(Emoji.Tokens.len(), 1);

	assert_eq!(Emoji.Tokens[0].Length, 2);
}

/// Sources larger than the byte bound fall back to one default token.
#[test]
fn oversized_source_falls_back_to_single_default_token() {

	let Source = "a".repeat(MAX_SOURCE_BYTES + 1);

	let Result = Engine::Fn(&Source, "rust");

	Dense(&Source, &Result);

	assert_eq!(Result.Tokens.len(), 1);

	assert_eq!(Result.Tokens[0].Foreground, 0);

	assert_eq!(Result.Tokens[0].FontStyle, 0);

	assert_eq!(Result.Tokens[0].Length as usize, MAX_SOURCE_BYTES + 1);
}

/// Reaching the token budget folds the un-tokenized tail into one
/// default-foreground token while keeping exact coverage.
#[test]
fn token_budget_folds_tail_into_default_foreground() {

	let Source = "a+".repeat(MAX_TOKENS + 100);

	let Result = Engine::Fn(&Source, "rust");

	Dense(&Source, &Result);

	assert!(Result.Tokens.len() <= MAX_TOKENS);

	let Last = Result.Tokens.last().expect("tail token");

	assert_eq!(Last.Foreground, Theme::FOREGROUND_DEFAULT);

	assert_eq!(Last.FontStyle, 0);
}

/// Incomplete, hostile and non-ASCII inputs never panic and always produce
/// exact coverage for every supported language.
#[test]
fn incomplete_and_unicode_inputs_are_covered() {

	for ID in [
		"rust",

		"javascript",

		"typescript",

		"json",

		"jsonc",

		"python",

		"c",

		"cpp",

		"csharp",

		"java",

		"go",

		"shellscript",

		"yaml",

		"toml",

		"css",

		"scss",

		"less",

		"html",

		"xml",

		"markdown",

		"sql",
	] {
		for Snippet in [
			"\"unterminated",

			"'unterminated",

			"/* open",

			"```",

			"`${",

			"\\",

			"é😀中文",

			"fn \u{0}\u{1}",

			"'''",

			"\"\"\"",

			"<!--",

			"<div",

			"{\"a\":",

			"|",

			"a: &",

			"SELECT 'x",

			"#!/bin",

			"r#\"",

			"'a",

			"0x",

			"1e",

			"\\u{1F600}",

			"~~",

			"**",

			"[",

			"<https://",

			"---",
		] {
			let Result = Engine::Fn(Snippet, ID);

			Dense(Snippet, &Result);

			if !Snippet.is_empty() {
				assert!(
					!Result.Tokens.is_empty(),

					"language {ID} produced no tokens for {Snippet:?}"
				);
			}
		}
	}
}

/// Reuse-first retirement regression: the hand-written grammar engine and the
/// 26 grammar language mappings stay removed, while every pre-existing lexer
/// language remains mapped. The static assertions also prove Mountain no longer
/// overrides `ComputeFullSyntaxHighlighting` or claims the tokenization effects
/// (the upstream `MainThreadLanguages` original serves them).
#[test]
fn RetiredGrammarAndNativeHighlightingStayUpstreamOwned() {

	let Manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Syntax = Manifest.join(
		"Configuration/Source/Environment/Language/LanguageFeatureProvider/SyntaxHighlighting",
	);

	assert!(!Syntax.join("Grammar.rs").exists());

	assert!(!Syntax.join("Grammar").exists());

	let Provider = Manifest.join(
		"Configuration/Source/Environment/Language/LanguageFeatureProvider",
	);

	assert!(
		!Provider
			.join("Methods/Status/ComputeFullSyntaxHighlightingImpl.rs")
			.exists()
	);

	assert!(
		!std::fs::read_to_string(Provider.join("Contract/ImplRegistry.rs"))
			.expect("read language registry impl")
			.contains("fn ComputeFullSyntaxHighlighting(")
	);

	let Effect = std::fs::read_to_string(Manifest.join(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Languages/CreateEffect.rs",
	))
	.expect("read Languages effect");

	assert!(!Effect.contains("\"computeFullSyntaxHighlighting\" =>"));

	assert!(!Effect.contains("\"tokensAtPosition\" =>"));

	// The pre-existing lexer language set is intact; grammar-only ids are no
	// longer mapped by this module.
	for ID in [
		"rust",

		"javascript",

		"typescript",

		"json",

		"jsonc",

		"python",

		"c",

		"cpp",

		"csharp",

		"java",

		"go",

		"shellscript",

		"yaml",

		"toml",

		"css",

		"scss",

		"less",

		"html",

		"xml",

		"markdown",

		"sql",
	] {
		assert!(
			LanguageOf(ID).is_some(),

			"pre-existing lexer language {ID} must remain mapped"
		);
	}

	for ID in [
		"lua",

		"ruby",

		"php",

		"perl",

		"powershell",

		"dart",

		"swift",

		"groovy",

		"clojure",

		"fsharp",

		"vb",

		"r",

		"julia",

		"latex",

		"diff",

		"dockerfile",

		"makefile",

		"ini",

		"properties",

		"bat",

		"hlsl",

		"shaderlab",

		"handlebars",

		"pug",

		"coffeescript",

		"objective-c",
	] {
		assert!(
			LanguageOf(ID).is_none(),

			"retired grammar language {ID} must not be mapped"
		);
	}
}
