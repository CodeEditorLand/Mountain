//! # LibraryMountain::ExtensionManagement::Gallery::Options::Search_Filters: search-text filters
//!
//! ## Contract
//!
//! - `SearchFiltersRow::Struct`: the free text of a gallery search with its
//!   `category:`, `tag:` and `featured` terms removed, plus the extracted
//!   categories, tags and the featured flag.
//! - `Extract(<text>) -> SearchFiltersRow`: parses every `category:` and `tag:`
//!   term (bare or double-quoted) and every standalone `featured` word out of
//!   the free text; runs of whitespace collapse to one space.
//! - `Extract_Category(<text>) -> (String, Option<String>)`: the category-only
//!   variant the router uses to log and select the registry category while
//!   leaving `tag:`/`featured` for this owner's full parse.
//! - The token shapes follow the workbench's own gallery query regexes
//!   (`category:`/`tag:` with an optional quoted value, `featured` as a word).
//!
//! ## Limits
//!
//! - Only the first category is applied as the Open VSX `category` parameter
//!   (the registry accepts one); extra category terms are still removed from
//!   the free text.
//! - Matching is plain substring search for the prefixes (so `subcategory:x`
//!   behaves like the workbench regex); no query grammar is evaluated.

/// Parsed search-text filters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchFiltersRow {
	/// Free text with the filter terms removed.
	pub Text: String,

	/// `category:` values in text order.
	pub Categories: Vec<String>,

	/// `tag:` values in text order.
	pub Tags: Vec<String>,

	/// Whether a `featured` term was present.
	pub Featured: bool,
}

/// Parses every `category:`, `tag:` and `featured` filter out of `Text`.
pub fn Extract(Text: &str) -> SearchFiltersRow {
	let (Text, Categories) = Take_Term(Text, "category:");

	let (Text, Featured) = Take_Featured(&Text);

	let (Text, Tags) = Take_Term(&Text, "tag:");

	SearchFiltersRow { Categories, Featured, Tags, Text }
}

/// Parses only `category:` terms, leaving `tag:`/`featured` in the text.
pub fn Extract_Category(Text: &str) -> (String, Option<String>) {
	let (Text, Categories) = Take_Term(Text, "category:");

	(Text, Categories.into_iter().next())
}

/// Removes every occurrence of `Prefix` with its bare or quoted value.
fn Take_Term(Text: &str, Prefix: &str) -> (String, Vec<String>) {
	let mut Remaining = Text.to_string();

	let mut Values: Vec<String> = Vec::new();

	loop {
		let Lower = Remaining.to_ascii_lowercase();

		let Some(Index) = Lower.find(Prefix) else {
			break;
		};

		let Start = Index + Prefix.len();

		let Rest = &Remaining[Start..];

		let (Value, End) = match Rest.strip_prefix('"') {
			Some(Quoted) => {
				match Quoted.find('"') {
					Some(Close) => {
						(Quoted[..Close].to_string(), Start + 1 + Close + 1)
					},

					None => (Quoted.to_string(), Remaining.len()),
				}
			},

			None => {
				let End = Rest
					.find(char::is_whitespace)
					.map(|Offset| Start + Offset)
					.unwrap_or(Remaining.len());

				(Rest[..End - Start].to_string(), End)
			},
		};

		let Value = Value.trim();

		if !Value.is_empty() {
			Values.push(Value.to_string());
		}

		let Collapsed =
			format!("{} {}", &Remaining[..Index], &Remaining[End..])
				.split_whitespace()
				.collect::<Vec<_>>()
				.join(" ");

		if Collapsed == Remaining {
			break;
		}

		Remaining = Collapsed;
	}

	(Remaining, Values)
}

/// Removes standalone `featured` words and reports whether any was present.
fn Take_Featured(Text: &str) -> (String, bool) {
	let mut Featured = false;

	let Kept: Vec<&str> = Text
		.split_whitespace()
		.filter(|Token| {
			if Token.eq_ignore_ascii_case("featured") {
				Featured = true;

				false
			} else {
				true
			}
		})
		.collect();

	(Kept.join(" "), Featured)
}
