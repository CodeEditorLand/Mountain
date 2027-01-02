//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Sink: dense token sink
//!
//! ## Contract
//!
//! - `Push(Foreground, FontStyle, Text)` appends `Text` as a dense token,
//!   merging it into the previous token when both style fields match; token
//!   lengths are UTF-16 code units so non-BMP characters count as two.
//! - `PushScope(Scope, Text)` resolves the scope through `Theme::StyleOf` and
//!   pushes with the resolved style.
//! - `Finish(Source)` returns the tokens; when the token budget
//!   (`Limits::MAX_TOKENS`) was reached, every byte after the last accepted
//!   token becomes one default-foreground tail token so the result still covers
//!   the whole source exactly.
//! - `MUST` ignore empty text and never panic on overflow (lengths saturate).

/// Accumulates dense same-style tokens and tracks UTF-16 coverage.
pub struct Sink {
	Tokens: Vec<Token::SyntaxHighlightingToken>,

	Covered: u64,

	Saturated: bool,
}

impl Sink {
	/// Creates an empty sink.
	pub fn New() -> Self {
		Self { Tokens: Vec::new(), Covered: 0, Saturated: false }
	}

	/// Appends `Text` with the given foreground index and font-style bitmask.
	pub fn Push(&mut self, Foreground: u32, FontStyle: u8, Text: &str) {
		if Text.is_empty() {
			return;
		}

		let Length = Text.encode_utf16().count() as u64;

		if self.Saturated {
			return;
		}

		if let Some(Last) = self.Tokens.last_mut() {
			if Last.Foreground == Foreground && Last.FontStyle == FontStyle {
				Last.Length = Last.Length.saturating_add(Length as u32);

				self.Covered = self.Covered.saturating_add(Length);

				return;
			}
		}

		if self.Tokens.len() >= MAX_TOKENS {
			self.Saturated = true;

			return;
		}

		self.Covered = self.Covered.saturating_add(Length);

		self.Tokens.push(Token::SyntaxHighlightingToken {
			Length: Length as u32,

			Foreground,

			FontStyle,
		});
	}

	/// Appends `Text` using the style mapped from `Scope`.
	pub fn PushScope(&mut self, Scope: Scope, Text: &str) {
		let Style = StyleOf(Scope);

		self.Push(Style.Foreground, Style.FontStyle, Text);
	}

	/// Finishes the token stream, adding a default-foreground tail for any
	/// source not covered because the token budget was reached.
	pub fn Finish(
		mut self,

		Source: &str,
	) -> Vec<Token::SyntaxHighlightingToken> {
		let Total = Source.encode_utf16().count() as u64;

		let Remaining = Total.saturating_sub(self.Covered);

		if Remaining == 0 {
			return self.Tokens;
		}

		let Length = Remaining.min(u64::from(u32::MAX)) as u32;

		if let Some(Last) = self.Tokens.last_mut() {
			if Last.Foreground == FOREGROUND_DEFAULT && Last.FontStyle == 0 {
				Last.Length = Last.Length.saturating_add(Length);

				return self.Tokens;
			}
		}

		if self.Tokens.len() < MAX_TOKENS || self.Tokens.is_empty() {
			self.Tokens.push(Token::SyntaxHighlightingToken {
				Length,

				Foreground: FOREGROUND_DEFAULT,

				FontStyle: 0,
			});
		} else if let Some(Last) = self.Tokens.last_mut() {
			// Keep the dense invariant at the budget: the final token absorbs
			// the un-tokenized tail as default-foreground text.
			Last.Foreground = FOREGROUND_DEFAULT;

			Last.FontStyle = 0;

			Last.Length = Last.Length.saturating_add(Length);
		}

		self.Tokens
	}
}

use Common::LanguageFeature::DTO::SyntaxHighlighting::Token;

use super::{
	Limits::MAX_TOKENS,
	Theme::{FOREGROUND_DEFAULT, Scope, StyleOf},
};
