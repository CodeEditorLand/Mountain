//! # Mountain::IPC::WindServiceHandlers::NativeDialog::ParseDialogFilters
//!
//! ## What this is
//!
//! Parses `options.filters` from a VS Code `showOpenDialog` call into the
//! `DialogFilter` shape the Tauri dialog plugin accepts (name defaults to
//! `"Files"`).
//!
//! ## What it refuses
//!
//! - Malformed or empty filter entries: skipped silently; the picker still
//!   opens without the filter hint.

use serde_json::Value;

use crate::IPC::WindServiceHandlers::NativeDialog::DialogFilter::DialogFilter;

pub fn Fn(Options:&Value) -> Vec<DialogFilter> {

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
