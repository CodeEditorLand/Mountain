//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Markup: HTML/XML lexer
//!
//! ## Contract
//!
//! - `Fn(Source, IsHtml, Sink)` tokenizes HTML/XML: `<!-- ... -->` comments,
//!   `<![CDATA[ ... ]]>` sections as strings, `<!...>` declarations and
//!   `<?...?>` processing instructions as keywords, tag delimiters and names
//!   (`Tag`), attribute names (`Attribute`), `=` as operator, quoted attribute
//!   values as strings (escapes not interpreted), unquoted values as strings,
//!   `>`/`/>` as punctuation, and entity references (`&amp;`, `&#123;`,
//!   `&#x1F;`) in text as constants.
//! - With `IsHtml`, the body of an opening `<script>` tag (not self-closing) up
//!   to the case-insensitive `</script` is lexed with the JavaScript lexer, and
//!   `<style>` up to `</style` with the CSS lexer; the closing tag itself is
//!   lexed normally afterwards. XML has no implicit raw-text elements.
//! - An unterminated comment/CDATA/declaration/PI/tag runs to the end of the
//!   source; a `<` that does not start a tag name is plain punctuation.
//! - `MUST` advance by whole UTF-8 characters and never panic on incomplete or
//!   arbitrary Unicode input.

use super::{Code, Css, Languages::Language, Scan, Sink::Sink, Theme::Scope};

/// Tokenizes `Source` as HTML (`IsHtml`) or XML.
pub fn Fn(Source:&str, IsHtml:bool, Sink:&mut Sink) {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Pos = 0usize;

	while Pos < Length {
		let Start = Pos;

		let Byte = Bytes[Pos];

		if Byte != b'<' {
			// Entity references in text.
			if Byte == b'&' {
				if let Some(End) = EntityEnd(Source, Pos) {
					Sink.PushScope(Scope::Constant, &Source[Start..End]);

					Pos = End;

					continue;
				}
			}

			// Plain text run up to the next `<` or `&`.
			let mut End = Scan::NextBoundary(Source, Pos);

			while End < Length && Bytes[End] != b'<' && Bytes[End] != b'&' {
				End = Scan::NextBoundary(Source, End);
			}

			Sink.PushScope(Scope::Default, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Comment.
		if Scan::StartsWith(Source, Pos, "<!--") {
			let End = FindUntil(Source, Pos + 4, "-->").unwrap_or(Length);

			Sink.PushScope(Scope::Comment, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// CDATA section.
		if Scan::StartsWith(Source, Pos, "<![CDATA[") {
			let End = FindUntil(Source, Pos + 9, "]]>").unwrap_or(Length);

			Sink.PushScope(Scope::String, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// DOCTYPE or other declaration.
		if Scan::StartsWith(Source, Pos, "<!") {
			let End = FindUntil(Source, Pos + 2, ">").unwrap_or(Length);

			Sink.PushScope(Scope::Keyword, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Processing instruction.
		if Scan::StartsWith(Source, Pos, "<?") {
			let End = FindUntil(Source, Pos + 2, "?>").unwrap_or(Length);

			Sink.PushScope(Scope::Keyword, &Source[Start..End]);

			Pos = End;

			continue;
		}

		// Tag.
		let mut Cursor = Pos + 1;

		let Closing = Bytes.get(Cursor) == Some(&b'/');

		if Closing {
			Cursor += 1;
		}

		Sink.PushScope(Scope::Punctuation, &Source[Pos..Cursor]);

		let NameStart = Cursor;

		while Cursor < Length {
			let Inner = Bytes[Cursor];

			if Inner.is_ascii_alphanumeric()
				|| matches!(Inner, b'_' | b':' | b'-' | b'.')
			{
				Cursor += 1;
			} else {
				break;
			}
		}

		let Name = &Source[NameStart..Cursor];

		if Cursor > NameStart {
			Sink.PushScope(Scope::Tag, Name);
		} else if !Closing {
			// A lone `<` that does not start a tag name: leave it as
			// punctuation and continue with the following text.
			Pos = Cursor;

			continue;
		}

		let mut SelfClosing = false;

		while Cursor < Length {
			let Inner = Bytes[Cursor];

			if Inner == b'>' {
				Sink.PushScope(Scope::Punctuation, &Source[Cursor..Cursor + 1]);

				Cursor += 1;

				break;
			}

			if Inner == b'/' && Bytes.get(Cursor + 1) == Some(&b'>') {
				Sink.PushScope(Scope::Punctuation, &Source[Cursor..Cursor + 2]);

				Cursor += 2;

				SelfClosing = true;

				break;
			}

			if Scan::IsWhitespaceByte(Inner) {
				let WsStart = Cursor;

				while Cursor < Length && Scan::IsWhitespaceByte(Bytes[Cursor]) {
					Cursor += 1;
				}

				Sink.PushScope(Scope::Default, &Source[WsStart..Cursor]);

				continue;
			}

			if Inner == b'=' {
				Sink.PushScope(Scope::Operator, &Source[Cursor..Cursor + 1]);

				Cursor += 1;

				continue;
			}

			if Inner == b'"' || Inner == b'\'' {
				let Close = if Inner == b'"' { "\"" } else { "'" };

				Cursor = Scan::DelimitedEnd(
					Source,
					Cursor,
					1,
					Close,
					true,
					false,
					false,
					Scope::String,
					Sink,
				);

				continue;
			}

			if Inner.is_ascii_alphabetic()
				|| matches!(Inner, b'_' | b':' | b'@')
				|| Inner >= 0x80
			{
				let AttrStart = Cursor;

				while Cursor < Length {
					let Attr = Bytes[Cursor];

					if Attr.is_ascii_alphanumeric()
						|| matches!(Attr, b'_' | b':' | b'-' | b'.' | b'@')
					{
						Cursor += 1;
					} else if Attr >= 0x80 {
						Cursor = Scan::NextBoundary(Source, Cursor);
					} else {
						break;
					}
				}

				Sink.PushScope(Scope::Attribute, &Source[AttrStart..Cursor]);

				continue;
			}

			// Unquoted attribute value or stray character.
			let ValueStart = Cursor;

			while Cursor < Length {
				let Value = Bytes[Cursor];

				if Scan::IsWhitespaceByte(Value)
					|| Value == b'>'
					|| Value == b'/'
				{
					break;
				}

				Cursor = Scan::NextBoundary(Source, Cursor);
			}

			if Cursor == ValueStart {
				Cursor += 1;
			}

			Sink.PushScope(Scope::String, &Source[ValueStart..Cursor]);
		}

		Pos = Cursor;

		// HTML raw-text elements: `<script>` is JavaScript, `<style>` is CSS.
		if IsHtml && !Closing && !SelfClosing {
			let LowerName = Name.to_ascii_lowercase();

			if LowerName == "script" || LowerName == "style" {
				let CloseNeedle = format!("</{}", LowerName);

				if let Some(Offset) =
					FindIgnoreAsciiCase(Source, Cursor, &CloseNeedle)
				{
					let Inner = &Source[Cursor..Offset];

					if !Inner.is_empty() {
						if LowerName == "script" {
							Code::Fn(Inner, Language::JavaScript, Sink);
						} else {
							Css::Fn(Inner, false, Sink);
						}
					}

					Pos = Offset;
				} else {
					let Inner = &Source[Cursor..];

					if !Inner.is_empty() {
						if LowerName == "script" {
							Code::Fn(Inner, Language::JavaScript, Sink);
						} else {
							Css::Fn(Inner, false, Sink);
						}
					}

					Pos = Length;
				}
			}
		}
	}
}

/// End index of an entity reference (`&name;`, `&#123;`, `&#x1F;`) at `Pos`,
/// or `None` when `Pos` does not start a complete reference.
fn EntityEnd(Source:&str, Pos:usize) -> Option<usize> {
	let Bytes = Source.as_bytes();

	let Length = Bytes.len();

	let mut Cursor = Pos + 1;

	if Cursor >= Length {
		return None;
	}

	if Bytes[Cursor] == b'#' {
		Cursor += 1;

		if Cursor < Length && (Bytes[Cursor] == b'x' || Bytes[Cursor] == b'X') {
			Cursor += 1;
		}

		let DigitsStart = Cursor;

		while Cursor < Length && Bytes[Cursor].is_ascii_hexdigit() {
			Cursor += 1;
		}

		if Cursor > DigitsStart && Bytes.get(Cursor) == Some(&b';') {
			return Some(Cursor + 1);
		}

		return None;
	}

	while Cursor < Length && Bytes[Cursor].is_ascii_alphanumeric() {
		Cursor += 1;
	}

	if Cursor > Pos + 1 && Bytes.get(Cursor) == Some(&b';') {
		Some(Cursor + 1)
	} else {
		None
	}
}

/// End index just past the first occurrence of `Needle` at or after `From`.
fn FindUntil(Source:&str, From:usize, Needle:&str) -> Option<usize> {
	Source.get(From..)?.find(Needle).map(|Offset| From + Offset + Needle.len())
}

/// Absolute byte index of the first ASCII-case-insensitive occurrence of the
/// already-lowercase `Needle` at or after `From`.
fn FindIgnoreAsciiCase(Source:&str, From:usize, Needle:&str) -> Option<usize> {
	let Haystack = Source.get(From..)?.to_ascii_lowercase();

	Haystack.find(Needle).map(|Offset| From + Offset)
}
