//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Tokenize: tokenize a when clause
//!
//! ## Contract
//!
//! - `Fn(Source) -> Result<Vec<Token::Enum>, String>`: tokenizes a when-clause
//!   source string following VS Code's context-key scanner (`scanner.ts`):
//!   - whitespace includes `\u{00A0}` (NoBreakSpace);
//!   - `==`/`===` and `!=`/`!==` are the same operators;
//!   - single-quoted strings are delimited by `'`; double quotes are ordinary
//!     word characters (VS Code keeps `"value"` as part of the string);
//!   - a regex literal `/pattern/flags` is scanned after `=~`; `/` inside a
//!     character class `[...]` does not close it, `\` escapes the next
//!     character, and only `i`, `g`, `s`, `m`, `y`, `u` are consumed as flags.
//!     `g`/`y` are dropped and `i`/`m`/`s` are kept in canonical order;
//!   - words accept VS Code's string character set (`<`, `>`, `*`, `?`, `+`,
//!     `[`, `]`, `^`, `,`, `#`, `@`, `;`, `"`, `%`, `$`, `\`, `:`, `/` after
//!     the first character) so keys such as `vim.use<C-r>` tokenize whole.
//! - Refuses unexpected characters, unterminated strings/regexes and a stray
//!   `=`/`&`/`|` with `Err(String)`.

/// Tokenize a when-clause source string.
pub(super) fn Fn(Source:&str) -> Result<Vec<Token>, String> {
	let mut Tokens = Vec::new();

	let Characters:Vec<char> = Source.chars().collect();

	let mut Index = 0usize;

	let mut ExpectRegex = false;

	while Index < Characters.len() {
		let Character = Characters[Index];

		if matches!(Character, ' ' | '\t' | '\r' | '\n' | '\u{00A0}') {
			Index += 1;

			continue;
		}

		let RegexExpected = ExpectRegex;

		ExpectRegex = false;

		match Character {
			'(' => {
				Tokens.push(Token::OpenParen);

				Index += 1;
			},

			')' => {
				Tokens.push(Token::CloseParen);

				Index += 1;
			},

			'!' => {
				if Characters.get(Index + 1) == Some(&'=') {
					Tokens.push(Token::NotEquals);

					Index += if Characters.get(Index + 2) == Some(&'=') {
						3
					} else {
						2
					};
				} else {
					Tokens.push(Token::Bang);

					Index += 1;
				}
			},

			'&' => {
				if Characters.get(Index + 1) == Some(&'&') {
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
				if Characters.get(Index + 1) == Some(&'|') {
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
				if Characters.get(Index + 1) == Some(&'=') {
					Tokens.push(Token::EqualsEquals);

					Index += if Characters.get(Index + 2) == Some(&'=') {
						3
					} else {
						2
					};
				} else if Characters.get(Index + 1) == Some(&'~') {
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
				if Characters.get(Index + 1) == Some(&'=') {
					Tokens.push(Token::LessOrEqual);

					Index += 2;
				} else {
					Tokens.push(Token::Less);

					Index += 1;
				}
			},

			'>' => {
				if Characters.get(Index + 1) == Some(&'=') {
					Tokens.push(Token::GreaterOrEqual);

					Index += 2;
				} else {
					Tokens.push(Token::Greater);

					Index += 1;
				}
			},

			'\'' => {
				let Start = Index + 1;

				let mut End = Start;

				while End < Characters.len() && Characters[End] != '\'' {
					End += 1;
				}

				if End >= Characters.len() {
					return Err(format!(
						"Unterminated string literal at offset {} in when \
						 clause",
						Index
					));
				}

				Tokens.push(Token::StringLiteral(
					Characters[Start..End].iter().collect(),
				));

				Index = End + 1;
			},

			'/' if RegexExpected => {
				let Start = Index + 1;

				let mut End = Start;

				let mut InClass = false;

				let mut Closed = false;

				while End < Characters.len() {
					let Current = Characters[End];

					if Current == '\\' {
						End += 2;

						continue;
					}

					if Current == '[' {
						InClass = true;
					} else if Current == ']' {
						InClass = false;
					} else if Current == '/' && !InClass {
						Closed = true;

						break;
					}

					End += 1;
				}

				if !Closed {
					return Err(format!(
						"Unterminated regex literal at offset {} in when \
						 clause",
						Index
					));
				}

				let Pattern:String = Characters[Start..End].iter().collect();

				let mut FlagEnd = End + 1;

				let mut Seen = String::new();

				while FlagEnd < Characters.len()
					&& matches!(
						Characters[FlagEnd],
						'i' | 'g' | 's' | 'm' | 'y' | 'u'
					) {
					let Flag = Characters[FlagEnd];

					if matches!(Flag, 'i' | 'm' | 's') && !Seen.contains(Flag) {
						Seen.push(Flag);
					}

					FlagEnd += 1;
				}

				let mut Flags = String::new();

				for Flag in ['i', 'm', 's'] {
					if Seen.contains(Flag) {
						Flags.push(Flag);
					}
				}

				Tokens.push(Token::Regex(Pattern, Flags));

				Index = FlagEnd;
			},

			_ => {
				if Character.is_ascii_digit()
					|| (Character == '-'
						&& Characters
							.get(Index + 1)
							.is_some_and(|C| C.is_ascii_digit()))
				{
					let Start = Index;

					let mut End = Index + 1;

					while End < Characters.len()
						&& (Characters[End].is_ascii_digit()
							|| Characters[End] == '.')
					{
						End += 1;
					}

					let Text:String = Characters[Start..End].iter().collect();

					Tokens.push(Token::Number(Text));

					Index = End;
				} else if IsWordStart(Character) {
					let Start = Index;

					let mut End = Index;

					while End < Characters.len()
						&& IsWordCharacter(Characters[End])
					{
						End += 1;
					}

					let Word:String = Characters[Start..End].iter().collect();

					match Word.as_str() {
						"in" => Tokens.push(Token::In),

						"not" => Tokens.push(Token::NotKeyword),

						_ => Tokens.push(Token::Identifier(Word)),
					}

					Index = End;
				} else {
					return Err(format!(
						"Unexpected character '{}' at offset {} in when \
						 clause",
						Character, Index
					));
				}
			},
		}
	}

	Ok(Tokens)
}

/// VS Code scanner `stringRe` characters (a word may not start with `/`,
/// which is always a regex delimiter there).
fn IsWordStart(Character:char) -> bool {
	Character != '/' && IsWordCharacter(Character)
}

/// VS Code scanner `stringRe` character class.
fn IsWordCharacter(Character:char) -> bool {
	Character.is_alphanumeric()
		|| matches!(
			Character,
			'_' | '.'
				| '-'
				| ':'
				| '/'
				| '\\'
				| '<'
				| '>'
				| '*'
				| '?'
				| '+'
				| '['
				| ']'
				| '^'
				| ','
				| '#'
				| '@'
				| ';'
				| '%'
				| '$'
				| '"'
		)
}

use super::super::Contract::Token::Enum as Token;
