//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Markdown: Markdown lexer
//!
//! ## Contract
//!
//! - `Fn(Source, Sink)` is line-oriented: ATX headings (`#`..`######` followed
//!   by space/EOL) are `Heading`; thematic breaks (`---`, `***`, `___` with
//!   optional spaces) and list markers (`-`, `*`, `+`, `1.`, `1)`) are
//!   keywords; block-quote lines (`>`) are `Quote`; fenced code blocks
//!   (backtick or tilde fence, at least three characters) emit the fence lines
//!   as keywords and lex the body with the language named in the info string
//!   when it is supported, otherwise as one `CodeSpan` token.
//! - Inline: backtick code spans are `CodeSpan`; `**...**`/`__...__` are
//!   `Bold`; `*...*`/`_..._` (at a word boundary) are `Italic`; `~~...~~` is
//!   `Strikethrough`; `[label](url)` emits punctuation delimiters with link
//!   text/URL as `Link`; `<https://...>`, `<http://...>` and `<mailto:...>`
//!   autolinks are `Link`; a backslash keeps itself and the next character as
//!   default text.
//! - Emphasis, links and code spans are matched within one line and do not
//!   nest; an unmatched delimiter is emitted as default text. A fenced block
//!   without a closing fence runs to the end of the source.
//! - `MUST` advance by whole UTF-8 characters and never panic on incomplete or
//!   arbitrary Unicode input.

use super::{Engine, Languages, Scan, Sink::Sink, Theme::Scope};

/// Tokenizes `Source` as Markdown.
pub fn Fn(Source:&str, Sink:&mut Sink) {
	let mut Lines:Vec<(usize, usize, usize)> = Vec::new();

	let mut Offset = 0usize;

	for Line in Source.split_inclusive('\n') {
		let Start = Offset;

		let FullEnd = Offset + Line.len();

		let ContentEnd =
			if Line.ends_with('\n') { FullEnd - 1 } else { FullEnd };

		Lines.push((Start, ContentEnd, FullEnd));

		Offset = FullEnd;
	}

	let mut Index = 0usize;

	while Index < Lines.len() {
		let (Start, ContentEnd, FullEnd) = Lines[Index];

		let Line = &Source[Start..ContentEnd];

		let Indent = LeadingIndentLen(Line);

		let Trimmed = &Line[Indent..];

		// Fenced code block.
		if let Some((FenceChar, FenceLen, Info)) = FenceStart(Trimmed) {
			let mut CloseIndex:Option<usize> = None;

			let mut Probe = Index + 1;

			while Probe < Lines.len() {
				let (ProbeStart, ProbeEnd, _) = Lines[Probe];

				let ProbeLine = &Source[ProbeStart..ProbeEnd];

				let ProbeIndent = LeadingIndentLen(ProbeLine);

				let ProbeTrimmed = &ProbeLine[ProbeIndent..];

				if IsClosingFence(ProbeTrimmed, FenceChar, FenceLen) {
					CloseIndex = Some(Probe);

					break;
				}

				Probe += 1;
			}

			if Indent > 0 {
				Sink.PushScope(Scope::Default, &Source[Start..Start + Indent]);
			}

			Sink.PushScope(Scope::Keyword, &Source[Start + Indent..ContentEnd]);

			PushNewline(Source, Sink, ContentEnd, FullEnd);

			let BodyEndLine = CloseIndex.unwrap_or(Lines.len());

			if BodyEndLine > Index + 1 {
				let BodyStart = Lines[Index + 1].0;

				let BodyFullEnd = Lines[BodyEndLine - 1].2;

				if BodyFullEnd > BodyStart {
					let Body = &Source[BodyStart..BodyFullEnd];

					match LanguageOfInfo(Info) {
						Some(Language) => Engine::LexWith(Body, Language, Sink),

						None => Sink.PushScope(Scope::CodeSpan, Body),
					}
				}
			}

			if let Some(Close) = CloseIndex {
				let (CloseStart, CloseEnd, CloseFullEnd) = Lines[Close];

				let CloseLine = &Source[CloseStart..CloseEnd];

				let CloseIndent = LeadingIndentLen(CloseLine);

				if CloseIndent > 0 {
					Sink.PushScope(
						Scope::Default,
						&Source[CloseStart..CloseStart + CloseIndent],
					);
				}

				Sink.PushScope(
					Scope::Keyword,
					&Source[CloseStart + CloseIndent..CloseEnd],
				);

				PushNewline(Source, Sink, CloseEnd, CloseFullEnd);

				Index = Close + 1;
			} else {
				Index = Lines.len();
			}

			continue;
		}

		// ATX heading.
		if HeadingPrefix(Trimmed).is_some() {
			if Indent > 0 {
				Sink.PushScope(Scope::Default, &Source[Start..Start + Indent]);
			}

			Sink.PushScope(Scope::Heading, &Source[Start + Indent..ContentEnd]);

			PushNewline(Source, Sink, ContentEnd, FullEnd);

			Index += 1;

			continue;
		}

		// Thematic break.
		if IsThematicBreak(Trimmed) {
			if Indent > 0 {
				Sink.PushScope(Scope::Default, &Source[Start..Start + Indent]);
			}

			Sink.PushScope(Scope::Keyword, &Source[Start + Indent..ContentEnd]);

			PushNewline(Source, Sink, ContentEnd, FullEnd);

			Index += 1;

			continue;
		}

		// Block quote.
		if Trimmed.starts_with('>') {
			if Indent > 0 {
				Sink.PushScope(Scope::Default, &Source[Start..Start + Indent]);
			}

			Sink.PushScope(Scope::Quote, &Source[Start + Indent..ContentEnd]);

			PushNewline(Source, Sink, ContentEnd, FullEnd);

			Index += 1;

			continue;
		}

		let mut Cursor = Start + Indent;

		if Indent > 0 {
			Sink.PushScope(Scope::Default, &Source[Start..Start + Indent]);
		}

		// List marker.
		if let Some(MarkerLen) = ListMarkerLen(Trimmed) {
			Sink.PushScope(Scope::Keyword, &Source[Cursor..Cursor + MarkerLen]);

			Cursor += MarkerLen;
		}

		LexInline(Source, Cursor, ContentEnd, Sink);

		PushNewline(Source, Sink, ContentEnd, FullEnd);

		Index += 1;
	}
}

/// Emits the line terminator (if any) as default text.
fn PushNewline(Source:&str, Sink:&mut Sink, ContentEnd:usize, FullEnd:usize) {
	if FullEnd > ContentEnd {
		Sink.PushScope(Scope::Default, &Source[ContentEnd..FullEnd]);
	}
}

/// Number of leading space/tab bytes in a line.
fn LeadingIndentLen(Line:&str) -> usize {
	Line.as_bytes()
		.iter()
		.take_while(|Byte| matches!(**Byte, b' ' | b'\t'))
		.count()
}

/// Detects an opening code fence: returns `(fence char, fence length, info)`.
fn FenceStart(Trimmed:&str) -> Option<(u8, usize, &str)> {
	let Bytes = Trimmed.as_bytes();

	let First = *Bytes.first()?;

	if First != b'`' && First != b'~' {
		return None;
	}

	let mut Len = 0usize;

	while Len < Bytes.len() && Bytes[Len] == First {
		Len += 1;
	}

	if Len < 3 {
		return None;
	}

	Some((First, Len, Trimmed[Len..].trim()))
}

/// Whether `Trimmed` closes a fence of at least `Len` `Char` characters and
/// nothing else but whitespace.
fn IsClosingFence(Trimmed:&str, Char:u8, Len:usize) -> bool {
	let Bytes = Trimmed.as_bytes();

	let mut Count = 0usize;

	while Count < Bytes.len() && Bytes[Count] == Char {
		Count += 1;
	}

	Count >= Len
		&& Bytes[Count..].iter().all(|Byte| matches!(Byte, b' ' | b'\t'))
}

/// Language of a fence info string (first whitespace-separated token).
fn LanguageOfInfo(Info:&str) -> Option<Languages::Language> {
	let Token = Info.split_whitespace().next()?;

	if Token.is_empty() {
		return None;
	}

	Languages::LanguageOf(Token)
}

/// Length of an ATX heading prefix (`#`..`######` followed by space/tab/EOL).
fn HeadingPrefix(Trimmed:&str) -> Option<usize> {
	let Bytes = Trimmed.as_bytes();

	let mut Count = 0usize;

	while Count < Bytes.len() && Count < 7 && Bytes[Count] == b'#' {
		Count += 1;
	}

	if Count == 0 || Count > 6 {
		return None;
	}

	match Bytes.get(Count) {
		None => Some(Count),

		Some(Byte) if *Byte == b' ' || *Byte == b'\t' => Some(Count),

		_ => None,
	}
}

/// Whether `Trimmed` is a thematic break: three or more `-`, `*` or `_` with
/// optional spaces/tabs between.
fn IsThematicBreak(Trimmed:&str) -> bool {
	let mut Marker:Option<u8> = None;

	let mut Count = 0usize;

	for Byte in Trimmed.bytes() {
		if Byte == b' ' || Byte == b'\t' {
			continue;
		}

		if !matches!(Byte, b'-' | b'*' | b'_') {
			return false;
		}

		match Marker {
			None => Marker = Some(Byte),

			Some(Existing) if Existing != Byte => return false,

			_ => {},
		}

		Count += 1;
	}

	Count >= 3
}

/// Length of a list marker at the start of `Trimmed` (`- `, `* `, `+ `, `1. `,
/// `1) `), including the trailing space.
fn ListMarkerLen(Trimmed:&str) -> Option<usize> {
	let Bytes = Trimmed.as_bytes();

	let First = *Bytes.first()?;

	if matches!(First, b'-' | b'*' | b'+') {
		if Bytes.len() == 1 || matches!(Bytes[1], b' ' | b'\t') {
			return Some(if Bytes.len() == 1 { 1 } else { 2 });
		}

		return None;
	}

	if First.is_ascii_digit() {
		let mut Cursor = 0usize;

		while Cursor < Bytes.len()
			&& Cursor < 9
			&& Bytes[Cursor].is_ascii_digit()
		{
			Cursor += 1;
		}

		if Cursor < Bytes.len()
			&& (Bytes[Cursor] == b'.' || Bytes[Cursor] == b')')
		{
			if Cursor + 1 < Bytes.len()
				&& matches!(Bytes[Cursor + 1], b' ' | b'\t')
			{
				return Some(Cursor + 2);
			}
		}
	}

	None
}

/// Lexes inline Markdown from `Cursor` to `End` (both char boundaries).
fn LexInline(Source:&str, mut Cursor:usize, End:usize, Sink:&mut Sink) {
	let Bytes = Source.as_bytes();

	while Cursor < End {
		let Byte = Bytes[Cursor];

		match Byte {
			b'`' => {
				let RunLen = RunLength(Source, Cursor, End, b'`');

				if let Some(CloseStart) =
					FindBacktickRun(Source, Cursor + RunLen, End, RunLen)
				{
					Sink.PushScope(
						Scope::CodeSpan,
						&Source[Cursor..CloseStart + RunLen],
					);

					Cursor = CloseStart + RunLen;
				} else {
					Sink.PushScope(
						Scope::Default,
						&Source[Cursor..Cursor + RunLen],
					);

					Cursor += RunLen;
				}
			},

			b'*' | b'_' => {
				let AtWordBoundary = Byte == b'*'
					|| Cursor == 0
					|| !Bytes[Cursor - 1].is_ascii_alphanumeric();

				let Double = Cursor + 1 < End && Bytes[Cursor + 1] == Byte;

				if Double && AtWordBoundary {
					let Needle = if Byte == b'*' { "**" } else { "__" };

					if let Some(Close) =
						FindDelimiter(Source, Cursor + 2, End, Needle)
					{
						if Close > Cursor + 2 {
							Sink.PushScope(
								Scope::Bold,
								&Source[Cursor..Close + 2],
							);

							Cursor = Close + 2;

							continue;
						}
					}
				}

				let NextByte = Bytes.get(Cursor + 1).copied();

				if AtWordBoundary
					&& !Double
					&& NextByte
						.is_some_and(|Next| !Scan::IsWhitespaceByte(Next))
				{
					if let Some(Close) = FindSingleDelimiter(
						Source,
						Cursor + 1,
						End,
						Byte,
						Byte == b'_',
					) {
						if Close > Cursor + 1 {
							Sink.PushScope(
								Scope::Italic,
								&Source[Cursor..Close + 1],
							);

							Cursor = Close + 1;

							continue;
						}
					}
				}

				Sink.PushScope(Scope::Default, &Source[Cursor..Cursor + 1]);

				Cursor += 1;
			},

			b'~' if Cursor + 1 < End && Bytes[Cursor + 1] == b'~' => {
				if let Some(Close) =
					FindDelimiter(Source, Cursor + 2, End, "~~")
				{
					if Close > Cursor + 2 {
						Sink.PushScope(
							Scope::Strikethrough,
							&Source[Cursor..Close + 2],
						);

						Cursor = Close + 2;

						continue;
					}
				}

				Sink.PushScope(Scope::Default, &Source[Cursor..Cursor + 2]);

				Cursor += 2;
			},

			b'[' => {
				if let Some((LabelEnd, DestEnd)) = LinkEnd(Source, Cursor, End)
				{
					Sink.PushScope(
						Scope::Punctuation,
						&Source[Cursor..Cursor + 1],
					);

					if LabelEnd > Cursor + 1 {
						Sink.PushScope(
							Scope::Link,
							&Source[Cursor + 1..LabelEnd],
						);
					}

					Sink.PushScope(
						Scope::Punctuation,
						&Source[LabelEnd..LabelEnd + 2],
					);

					if DestEnd > LabelEnd + 3 {
						Sink.PushScope(
							Scope::Link,
							&Source[LabelEnd + 2..DestEnd - 1],
						);
					}

					Sink.PushScope(
						Scope::Punctuation,
						&Source[DestEnd - 1..DestEnd],
					);

					Cursor = DestEnd;

					continue;
				}

				Sink.PushScope(Scope::Default, &Source[Cursor..Cursor + 1]);

				Cursor += 1;
			},

			b'<' => {
				if let Some(Close) =
					Source[Cursor..End].find('>').map(|Offset| Cursor + Offset)
				{
					let Inner = &Source[Cursor + 1..Close];

					if Inner.starts_with("http://")
						|| Inner.starts_with("https://")
						|| Inner.starts_with("mailto:")
					{
						Sink.PushScope(Scope::Link, &Source[Cursor..Close + 1]);

						Cursor = Close + 1;

						continue;
					}
				}

				Sink.PushScope(Scope::Default, &Source[Cursor..Cursor + 1]);

				Cursor += 1;
			},

			b'\\' if Cursor + 1 < End => {
				let Next = Scan::NextBoundary(Source, Cursor + 1).min(End);

				Sink.PushScope(Scope::Default, &Source[Cursor..Next]);

				Cursor = Next;
			},

			_ => {
				let mut Next = Scan::NextBoundary(Source, Cursor);

				while Next < End {
					let Current = Bytes[Next];

					if matches!(
						Current,
						b'`' | b'*' | b'_' | b'~' | b'[' | b'<' | b'\\'
					) {
						break;
					}

					Next = Scan::NextBoundary(Source, Next);
				}

				Sink.PushScope(Scope::Default, &Source[Cursor..Next]);

				Cursor = Next;
			},
		}
	}
}

/// Length of the run of `Byte` starting at `Start`.
fn RunLength(Source:&str, Start:usize, End:usize, Byte:u8) -> usize {
	let Bytes = Source.as_bytes();

	let mut Pos = Start;

	while Pos < End && Bytes[Pos] == Byte {
		Pos += 1;
	}

	Pos - Start
}

/// Start index of the next run of exactly `RunLen` backticks in `From..End`.
fn FindBacktickRun(
	Source:&str,

	From:usize,

	End:usize,

	RunLen:usize,
) -> Option<usize> {
	let Bytes = Source.as_bytes();

	let mut Pos = From;

	while Pos < End {
		if Bytes[Pos] == b'`' {
			let Count = RunLength(Source, Pos, End, b'`');

			if Count == RunLen {
				return Some(Pos);
			}

			Pos += Count;
		} else {
			Pos = Scan::NextBoundary(Source, Pos);
		}
	}

	None
}

/// Start index of `Needle` in `From..End`.
fn FindDelimiter(
	Source:&str,

	From:usize,

	End:usize,

	Needle:&str,
) -> Option<usize> {
	Source.get(From..End)?.find(Needle).map(|Offset| From + Offset)
}

/// Start index of a single `Byte` delimiter in `From..End`; with
/// `RequireBoundaryAfter`, a delimiter followed by an ASCII alphanumeric is
/// skipped (so `snake_case_name` stays one word).
fn FindSingleDelimiter(
	Source:&str,

	From:usize,

	End:usize,

	Byte:u8,

	RequireBoundaryAfter:bool,
) -> Option<usize> {
	let Bytes = Source.as_bytes();

	let mut Pos = From;

	while Pos < End {
		if Bytes[Pos] == Byte {
			if !RequireBoundaryAfter
				|| Bytes
					.get(Pos + 1)
					.is_none_or(|Next| !Next.is_ascii_alphanumeric())
			{
				return Some(Pos);
			}
		}

		Pos = Scan::NextBoundary(Source, Pos);
	}

	None
}

/// Parses `[label](url)` starting at `Open` (the `[`); returns
/// `(index of ']', index just past ')')` when both delimiters are on the line.
fn LinkEnd(Source:&str, Open:usize, End:usize) -> Option<(usize, usize)> {
	let Bytes = Source.as_bytes();

	let mut Cursor = Open + 1;

	while Cursor + 1 < End {
		if Bytes[Cursor] == b']' && Bytes[Cursor + 1] == b'(' {
			let LabelEnd = Cursor;

			let mut Close = Cursor + 2;

			while Close < End && Bytes[Close] != b')' {
				Close = Scan::NextBoundary(Source, Close);
			}

			if Close < End {
				return Some((LabelEnd, Close + 1));
			}

			return None;
		}

		Cursor = Scan::NextBoundary(Source, Cursor);
	}

	None
}
