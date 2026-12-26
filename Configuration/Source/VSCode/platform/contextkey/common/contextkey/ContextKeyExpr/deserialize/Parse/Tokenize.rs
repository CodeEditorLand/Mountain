//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Tokenize: tokenize a when clause
//!
//! ## Contract
//!
//! - `Fn(Source) -> Result<Vec<Token::Enum>, String>`: tokenizes a when-clause
//!   source string; the regex literal form is only valid immediately after
//!   `=~`, tracked with a small mode flag (mirrors VS Code's contextkey
//!   scanner).
//! - Refuses unexpected characters, unterminated strings/regexes and invalid
//!   numbers with `Err(String)`.

/// Tokenize a when-clause source string. The regex literal form is only
/// valid immediately after `=~`, which the tokenizer tracks with a small
/// mode flag (mirrors the scanner in VS Code's contextkey parser).
pub(super) fn Fn(Source:&str) -> Result<Vec<Token>, String> {

	let mut Tokens = Vec::new();

	let Bytes:Vec<char> = Source.chars().collect();

	let mut Index = 0usize;

	let mut ExpectRegex = false;

	while Index < Bytes.len() {
		let Character = Bytes[Index];

		match Character {
			' ' | '\t' | '\r' | '\n' => {
				Index += 1;
			},

			'(' => {
				Tokens.push(Token::OpenParen);

				Index += 1;
			},

			')' => {
				Tokens.push(Token::CloseParen);

				Index += 1;
			},

			'!' => {
				if Bytes.get(Index + 1) == Some(&'=') {
					Tokens.push(Token::NotEquals);

					Index += 2;
				} else {
					Tokens.push(Token::Bang);

					Index += 1;
				}
			},

			'&' => {
				if Bytes.get(Index + 1) == Some(&'&') {
					Tokens.push(Token::AndAnd);

					Index += 2;
				} else {
					return Err(format!(
						"Unexpected '&' at offset {} in when clause",

						Index
					));
				}
			},

			'|' => {
				if Bytes.get(Index + 1) == Some(&'|') {
					Tokens.push(Token::OrOr);

					Index += 2;
				} else {
					return Err(format!(
						"Unexpected '|' at offset {} in when clause",

						Index
					));
				}
			},

			'=' => {
				if Bytes.get(Index + 1) == Some(&'=') {
					Tokens.push(Token::EqualsEquals);

					Index += 2;
				} else if Bytes.get(Index + 1) == Some(&'~') {
					Tokens.push(Token::MatchesOperator);

					ExpectRegex = true;

					Index += 2;
				} else {
					return Err(format!(
						"Unexpected '=' at offset {} in when clause",

						Index
					));
				}
			},

			'<' => {
				if Bytes.get(Index + 1) == Some(&'=') {
					Tokens.push(Token::LessOrEqual);

					Index += 2;
				} else {
					Tokens.push(Token::Less);

					Index += 1;
				}
			},

			'>' => {
				if Bytes.get(Index + 1) == Some(&'=') {
					Tokens.push(Token::GreaterOrEqual);

					Index += 2;
				} else {
					Tokens.push(Token::Greater);

					Index += 1;
				}
			},

			'\'' | '"' => {
				let Start = Index + 1;

				let mut End = Start;

				while End < Bytes.len() && Bytes[End] != Character {
					End += 1;
				}

				if End >= Bytes.len() {
					return Err(format!(
						"Unterminated string literal at offset {} in when \
						 clause",
						Index
					));
				}

				Tokens.push(Token::StringLiteral(
					Bytes[Start..End].iter().collect(),
				));

				Index = End + 1;
			},

			'/' if ExpectRegex => {
				let Start = Index + 1;

				let mut End = Start;

				while End < Bytes.len() && Bytes[End] != '/' {
					if Bytes[End] == '\\' {
						End += 1;
					}

					End += 1;
				}

				if End >= Bytes.len() {
					return Err(format!(
						"Unterminated regex literal at offset {} in when \
						 clause",
						Index
					));
				}

				let Pattern:String = Bytes[Start..End].iter().collect();

				let mut FlagEnd = End + 1;

				let mut CaseInsensitive = false;

				while FlagEnd < Bytes.len()

					&& Bytes[FlagEnd].is_ascii_alphabetic()

				{
					if Bytes[FlagEnd] == 'i' {
						CaseInsensitive = true;
					}

					FlagEnd += 1;
				}

				Tokens.push(Token::Regex(Pattern, CaseInsensitive));

				ExpectRegex = false;

				Index = FlagEnd;
			},

			_ => {
				if Character.is_ascii_digit()

					|| (Character == '-'
						&& Bytes
							.get(Index + 1)
							.is_some_and(|C| C.is_ascii_digit()))

				{
					let Start = Index;

					let mut End = Index + 1;

					while End < Bytes.len()

						&& (Bytes[End].is_ascii_digit() || Bytes[End] == '.')

					{
						End += 1;
					}

					let Text:String = Bytes[Start..End].iter().collect();

					Tokens.push(Token::Number(Text.parse::<f64>().map_err(
						|_| format!("Invalid number '{}' in when clause", Text),
					)?));

					Index = End;
				} else if Character.is_alphanumeric()

					|| Character == '_'
					|| Character == '.'
					|| Character == '-'
				{
					let Start = Index;

					let mut End = Index;

					while End < Bytes.len()

						&& (Bytes[End].is_alphanumeric()
							|| Bytes[End] == '_'
							|| Bytes[End] == '.'
							|| Bytes[End] == '-'
							|| Bytes[End] == ':'
							|| Bytes[End] == '/')

					{
						End += 1;
					}

					let Word:String = Bytes[Start..End].iter().collect();

					match Word.as_str() {
						"in" => Tokens.push(Token::In),

						"not" => Tokens.push(Token::NotKeyword),

						_ => Tokens.push(Token::Identifier(Word)),
					}

					Index = End;
				} else {
					return Err(format!(
						"Unexpected character '{}' at offset {} in when clause",

						Character, Index
					));
				}
			},
		}
	}

	Ok(Tokens)
}

use super::super::Contract::Token::Enum as Token;
