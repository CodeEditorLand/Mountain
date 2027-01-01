//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeDialog::ParseDialogFilters: parse dialog filter options
//!
//! ## Contract
//!
//! - `Fn(<Options>) -> Vec<DialogFilter>`: parses `options.filters` from a VS
//!   Code `showOpenDialog` call into `DialogFilter` entries; a missing or
//!   non-string `name` defaults to `"Files"`.
//! - Also backs the `nativeDialog:parseDialogFilters` wire method, whose
//!   handler returns the parsed entries as `{ name, extensions }` objects.
//! - Refuses malformed filter entries or entries with no string extensions by
//!   skipping them (mechanism: `filter_map`/`if Extensions.is_empty()`).
//!
//! ## Limits
//!
//! - Does not validate extension syntax or de-duplicate filters; a missing or
//!   non-list `filters` field yields an empty vector.

/// Parses `options.filters` into dialog filter entries.
///
/// Malformed entries and entries with no string extensions are skipped.
pub fn Fn(Options: &Value) -> Vec<DialogFilter> {
	M!(Options
		|> Key("filters")
		|> Listed
		|> Map(|Array| {
			Array
				.iter()
				.filter_map(|Entry| {
					let Name = M!(Entry |> Key("name") |> Texted |> Or("Files") |> Genic);

					let Extensions:Vec<String> = M!(Entry
						|> Key("extensions")
						|> Listed
						|> Map(|List| {
							List.iter()
								.filter_map(|V| V.as_str().map(str::to_string))
								.collect()
						})
						|> Default);

					if Extensions.is_empty() {
						None
					} else {
						Some(DialogFilter { Name, Extensions })
					}
				})
				.collect()
		})
		|> Default)
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::Native::NativeDialog::DialogFilter::DialogFilter;
