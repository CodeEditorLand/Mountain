//! # LibraryMountain::ExtensionManagement::CLI::List: list installed extensions
//!
//! ## Contract
//!
//! - `Fn(<Root>, <ShowVersions>, <Category>) -> Result<Vec<String>, String>`:
//!   returns one line per installed user extension (`id` or `id@version` when
//!   `ShowVersions`), sorted by identifier.
//! - A category filter keeps extensions whose manifest `categories` contains it
//!   case-insensitively; an empty category lists the categories that are
//!   present (`Possible Categories:` followed by the sorted lowercased names),
//!   matching VS Code's `--category` behaviour without a hand-maintained
//!   category table.
//! - Refuses nothing; an unreadable root lists nothing.
//!
//! ## Limits
//!
//! - Deduplicates by identifier (one installed directory per identifier is the
//!   scanner contract; a second copy is dropped from the output).
//! - Does not validate the category against the VS Code product category list.

/// Lists the installed user extension lines.
pub fn Fn(
	Root: &Path,

	ShowVersions: bool,

	Category: Option<&str>,
) -> Result<Vec<String>, String> {
	let Rows = super::Scan::Fn(Root);

	if let Some(Category) = Category {
		if Category.is_empty() {
			let mut Categories: Vec<String> = Rows
				.iter()
				.flat_map(|Row| {
					Row.Categories.iter().map(|Name| Name.to_lowercase())
				})
				.collect();

			Categories.sort();

			Categories.dedup();

			let mut Lines: Vec<String> =
				vec![String::from("Possible Categories:")];

			Lines.extend(Categories);

			return Ok(Lines);
		}
	}

	let mut Lines: Vec<String> = Vec::new();

	let mut LastID: Option<String> = None;

	for Row in Rows {
		let Key = Row.ID.to_lowercase();

		if LastID.as_deref() == Some(Key.as_str()) {
			continue;
		}

		if let Some(Wanted) = Category {
			if !Row
				.Categories
				.iter()
				.any(|Name| Name.eq_ignore_ascii_case(Wanted))
			{
				continue;
			}
		}

		LastID = Some(Key);

		Lines.push(match ShowVersions {
			true => format!("{}@{}", Row.ID, Row.Version),

			false => Row.ID.clone(),
		});
	}

	Ok(Lines)
}

use std::path::Path;
