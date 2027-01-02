//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Engine: highlighting entry point
//!
//! ## Contract
//!
//! - `Fn(Source, LanguageID) -> SyntaxHighlighting::DTOSyntaxHighlighting` is
//!   the pure entry point behind `ComputeFullSyntaxHighlightingImpl`: it checks
//!   the byte bound, resolves `LanguageID` through `Languages::LanguageOf`,
//!   lexes into a `Sink::Sink`, finishes the dense token stream and returns the
//!   fixed dark-plus `ColorMap` with the tokens.
//! - A source larger than `Limits::MAX_SOURCE_BYTES` or an unknown/plaintext
//!   language id returns the whole source as one default-foreground token
//!   (`ColorMap[0]`, no font style) without lexing, matching the previous
//!   fallback behaviour; an empty source returns no tokens.
//! - `LexWith(Source, Language, Sink)` dispatches to the language lexer and is
//!   also used by the Markdown fenced-code path; it does not check the byte
//!   bound (the top-level entry already bounded the whole document).
//! - `MUST` produce tokens that cover the source exactly in UTF-16 code units
//!   and indices that are valid into `ColorMap`.

/// Highlights `Source` for the VS Code language id `LanguageID`.
pub fn Fn(
	Source: &str,

	LanguageID: &str,
) -> SyntaxHighlighting::DTOSyntaxHighlighting {
	if Source.len() > MAX_SOURCE_BYTES {
		return DefaultResult(Source);
	}

	let Some(Language) = LanguageOf(LanguageID) else {
		return DefaultResult(Source);
	};

	let mut Sink = Sink::New();

	LexWith(Source, Language, &mut Sink);

	let Tokens = Sink.Finish(Source);

	SyntaxHighlighting::DTOSyntaxHighlighting {
		ColorMap: Theme::ColorMapOf(),

		Tokens,
	}
}

/// Dispatches `Source` to the lexer for `Language`.
pub fn LexWith(Source: &str, Language: Language, Sink: &mut Sink) {
	match Language {
		Language::Rust
		| Language::JavaScript
		| Language::TypeScript
		| Language::C
		| Language::Cpp
		| Language::CSharp
		| Language::Java
		| Language::Go
		| Language::SQL => Code::Fn(Source, Language, Sink),

		Language::Python => Python::Fn(Source, Sink),

		Language::Shell => Shell::Fn(Source, Sink),

		Language::JSON => JSON::Fn(Source, false, Sink),

		Language::JSONC => JSON::Fn(Source, true, Sink),

		Language::YAML => YAML::Fn(Source, Sink),

		Language::TOML => TOML::Fn(Source, Sink),

		Language::CSS => CSS::Fn(Source, false, Sink),

		Language::Scss | Language::Less => CSS::Fn(Source, true, Sink),

		Language::HTML => Markup::Fn(Source, true, Sink),

		Language::XML => Markup::Fn(Source, false, Sink),

		Language::Markdown => Markdown::Fn(Source, Sink),
	}
}

/// The whole-source default-foreground fallback.
fn DefaultResult(Source: &str) -> SyntaxHighlighting::DTOSyntaxHighlighting {
	let Length = Source.encode_utf16().count();

	let mut Tokens = Vec::new();

	let mut Remaining = Length;

	while Remaining > 0 {
		let Chunk = Remaining.min(u32::MAX as usize);

		Tokens.push(Token::SyntaxHighlightingToken {
			Length: Chunk as u32,

			Foreground: Theme::FOREGROUND_DEFAULT,

			FontStyle: 0,
		});

		Remaining -= Chunk;
	}

	SyntaxHighlighting::DTOSyntaxHighlighting {
		ColorMap: Theme::ColorMapOf(),

		Tokens,
	}
}

use Common::LanguageFeature::DTO::{
	SyntaxHighlighting,
	SyntaxHighlighting::Token,
};

use super::{
	CSS,
	Code,
	JSON,
	Languages::{Language, LanguageOf},
	Limits::MAX_SOURCE_BYTES,
	Markdown,
	Markup,
	Python,
	Shell,
	Sink::Sink,
	TOML,
	Theme,
	YAML,
};
