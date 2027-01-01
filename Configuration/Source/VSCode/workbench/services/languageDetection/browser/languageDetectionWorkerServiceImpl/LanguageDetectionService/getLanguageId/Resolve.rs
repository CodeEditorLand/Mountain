//! # LibraryMountain::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId::Resolve: shared language-association matcher
//!
//! ## Contract
//!
//! - `Selection::New(LowerFilename, LowerPath)`: one candidate accumulator for
//!   a lowercased basename and normalized lowercased path (`\` -> `/`).
//! - `Offer_Filename` / `Offer_Pattern` / `Offer_Extension`: feed candidates in
//!   registration order. Exact filename matches keep the last offer; patterns
//!   and extensions keep the longest match and, on equal length, the last offer
//!   (VS Code `languagesAssociations.ts`: scan registrations in reverse, last
//!   registered wins, strictly longer replaces).
//! - `Offer_Builtin`: feeds the generated typed tables
//!   (`Generated_Fact_LanguageAssociations::{FILENAMES,FILENAME_PATTERNS,
//!   EXTENSIONS}`) in their canonical order.
//! - `Offer_Contribution`: feeds one `contributes.languages[]` entry (extension
//!   runtime contributions): each `extensions`, `filenames` and
//!   `filenamePatterns` list verbatim in manifest declaration order. One
//!   matcher serves both the generated built-in tables and runtime scanned
//!   extension contributions, so the tie rules are identical.
//! - `Resolve`: exact filename wins over the longest matching filename pattern,
//!   which wins over the longest matching extension suffix; `None` when nothing
//!   matches (callers fall back to `"plaintext"`).
//! - `Pattern_Matches`: case-insensitive glob matching over already-lowercased
//!   pattern/target. Patterns without `/` match the basename; patterns with `/`
//!   match the full normalized path. Supports `**/` (zero or more path
//!   segments), `**` (any bytes), `*` (bytes except `/`), `?` (one non-`/`
//!   byte), `{a,b}` alternatives and `[...]`/`[!...]` character classes.
//!
//! ## Limits
//!
//! - Extended glob syntax (for example extglob `!(...)`) is not supported; only
//!   the forms used by VS Code's built-in `filenamePatterns` are.
//! - First-line/shebang detection and user-configured `files.associations` are
//!   outside this path matcher.

/// One lowercased-filename candidate accumulator.
pub(crate) struct Selection {
	LowerFilename: String,

	LowerPath: String,

	Filename: Option<String>,

	Pattern: Option<(usize, String)>,

	Extension: Option<(usize, String)>,
}

impl Selection {
	/// Start one selection for a lowercased basename and normalized lowercased
	/// path.
	pub(crate) fn New(LowerFilename: &str, LowerPath: &str) -> Self {
		Selection {
			LowerFilename: LowerFilename.to_string(),

			LowerPath: LowerPath.to_string(),

			Filename: None,

			Pattern: None,

			Extension: None,
		}
	}

	/// Offer one exact filename association in registration order.
	pub(crate) fn Offer_Filename(&mut self, Filename: &str, Language: &str) {
		if !Filename.is_empty()
			&& Filename.eq_ignore_ascii_case(&self.LowerFilename)
		{
			self.Filename = Some(Language.to_string());
		}
	}

	/// Offer one filename glob association in registration order.
	pub(crate) fn Offer_Pattern(&mut self, Pattern: &str, Language: &str) {
		if Pattern.is_empty() {
			return;
		}

		let Lower = Pattern.to_ascii_lowercase();

		let Longest = self
			.Pattern
			.as_ref()
			.map_or(true, |(Longest, _)| Lower.len() >= *Longest);

		if Longest
			&& Pattern_Matches(&Lower, &self.LowerFilename, &self.LowerPath)
		{
			self.Pattern = Some((Lower.len(), Language.to_string()));
		}
	}

	/// Offer one extension suffix association in registration order.
	pub(crate) fn Offer_Extension(&mut self, Extension: &str, Language: &str) {
		if Extension.is_empty() {
			return;
		}

		let Lower = Extension.to_ascii_lowercase();

		let Longest = self
			.Extension
			.as_ref()
			.map_or(true, |(Longest, _)| Lower.len() >= *Longest);

		if Longest && self.LowerFilename.ends_with(&Lower) {
			self.Extension = Some((Lower.len(), Language.to_string()));
		}
	}

	/// Resolve exact filename, then longest pattern, then longest extension.
	pub(crate) fn Resolve(self) -> Option<String> {
		self.Filename
			.or_else(|| self.Pattern.map(|(_, Language)| Language))
			.or_else(|| self.Extension.map(|(_, Language)| Language))
	}
}

/// Feed the generated built-in language-association tables in canonical order.
pub(crate) fn Offer_Builtin(Selection: &mut Selection) {
	for Row in crate::Generated_Fact_LanguageAssociations::FILENAMES {
		Selection.Offer_Filename(Row.Filename, Row.Language);
	}

	for Row in crate::Generated_Fact_LanguageAssociations::FILENAME_PATTERNS {
		Selection.Offer_Pattern(Row.Pattern, Row.Language);
	}

	for Row in crate::Generated_Fact_LanguageAssociations::EXTENSIONS {
		Selection.Offer_Extension(Row.Extension, Row.Language);
	}
}

/// Feed one language contribution's declared associations to `Selection`.
///
/// `Extensions`, `Filenames` and `Filename_Patterns` are the lists of one
/// manifest `contributes.languages[]` entry, offered in manifest order
/// (extensions, then filenames, then filenamePatterns). Nothing is sorted or
/// deduplicated: a later equal-length association must replace the earlier one,
/// matching VS Code's last-registered rule. External manifest strings are
/// filtered only for emptiness; their casing is preserved.
pub(crate) fn Offer_Contribution(
	Selection: &mut Selection,

	Language: &str,

	Extensions: &[String],

	Filenames: &[String],

	Filename_Patterns: &[String],
) {
	for Extension in Extensions {
		Selection.Offer_Extension(Extension, Language);
	}

	for Filename in Filenames {
		Selection.Offer_Filename(Filename, Language);
	}

	for Pattern in Filename_Patterns {
		Selection.Offer_Pattern(Pattern, Language);
	}
}

/// Whether a lowercased glob pattern matches the lowercased filename or path.
pub(crate) fn Pattern_Matches(
	Pattern: &str,

	LowerFilename: &str,

	LowerPath: &str,
) -> bool {
	let Target = match Pattern.contains('/') {
		true => LowerPath,

		false => LowerFilename,
	};

	Glob(Pattern.as_bytes(), Target.as_bytes())
}

fn Find_Close(Pattern: &[u8], Open: usize, Close: u8) -> Option<usize> {
	let mut Index = Open + 1;

	while Index < Pattern.len() {
		if Pattern[Index] == Close {
			return Some(Index);
		}

		Index += 1;
	}

	None
}

fn Match_Class(Class: &[u8], Byte: u8) -> bool {
	if Byte == b'/' {
		return false;
	}

	let (Negated, Body) = match Class.first() {
		Some(b'!') | Some(b'^') => (true, &Class[1..]),

		_ => (false, Class),
	};

	let mut Matched = false;

	let mut Index = 0usize;

	while Index < Body.len() {
		let Start = Body[Index];

		if Index + 2 < Body.len() && Body[Index + 1] == b'-' {
			if Start <= Byte && Byte <= Body[Index + 2] {
				Matched = true;
			}

			Index += 3;

			continue;
		}

		if Start == Byte {
			Matched = true;
		}

		Index += 1;
	}

	Matched != Negated
}

fn Glob(Pattern: &[u8], Target: &[u8]) -> bool {
	if Pattern.is_empty() {
		return Target.is_empty();
	}

	if Pattern.starts_with(b"**/") {
		if Glob(&Pattern[3..], Target) {
			return true;
		}

		for Index in 0..Target.len() {
			if Target[Index] == b'/'
				&& Glob(&Pattern[3..], &Target[Index + 1..])
			{
				return true;
			}
		}

		return false;
	}

	if Pattern.starts_with(b"**") {
		if Glob(&Pattern[2..], Target) {
			return true;
		}

		for Index in 1..=Target.len() {
			if Glob(&Pattern[2..], &Target[Index..]) {
				return true;
			}
		}

		return false;
	}

	match Pattern[0] {
		b'*' => {
			if Glob(&Pattern[1..], Target) {
				return true;
			}

			for Index in 1..=Target.len() {
				if Target[Index - 1] == b'/' {
					break;
				}

				if Glob(&Pattern[1..], &Target[Index..]) {
					return true;
				}
			}

			false
		},

		b'?' => {
			!Target.is_empty()
				&& Target[0] != b'/'
				&& Glob(&Pattern[1..], &Target[1..])
		},

		b'{' => {
			let Some(Close) = Find_Close(Pattern, 0, b'}') else {
				return !Target.is_empty()
					&& Target[0] == b'{'
					&& Glob(&Pattern[1..], &Target[1..]);
			};

			let Inner = &Pattern[1..Close];

			let Rest = &Pattern[Close + 1..];

			let mut Start = 0usize;

			for Index in 0..=Inner.len() {
				if Index == Inner.len() || Inner[Index] == b',' {
					let mut Combined: Vec<u8> =
						Vec::with_capacity(Index - Start + Rest.len());

					Combined.extend_from_slice(&Inner[Start..Index]);

					Combined.extend_from_slice(Rest);

					if Glob(&Combined, Target) {
						return true;
					}

					Start = Index + 1;
				}
			}

			false
		},

		b'[' => {
			let Some(Close) = Find_Close(Pattern, 0, b']') else {
				return !Target.is_empty()
					&& Target[0] == b'['
					&& Glob(&Pattern[1..], &Target[1..]);
			};

			!Target.is_empty()
				&& Match_Class(&Pattern[1..Close], Target[0])
				&& Glob(&Pattern[Close + 1..], &Target[1..])
		},

		Byte => {
			!Target.is_empty()
				&& Target[0] == Byte
				&& Glob(&Pattern[1..], &Target[1..])
		},
	}
}
