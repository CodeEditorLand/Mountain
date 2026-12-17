//! # Mountain::IPC::WindServiceHandlers::Extension::VsixPathFromArgs
//!
//! ## What this is
//!
//! Extracts a filesystem path from the first arg of `extensions:install`:
//! accepts a raw string (`file:///…` or absolute path) or a Tauri-serialised
//! `URIComponents` object (`external` or `path`), collapsing both to one
//! `PathBuf`; `file` URIs use `to_file_path`, other strings pass through.
//!
//! ## What it refuses
//!
//! - A missing or malformed arg: returns `None`.

use std::path::PathBuf;

use serde_json::Value;

pub fn Fn(Args:&[Value]) -> Option<PathBuf> {
	let Raw = Args.first()?;

	let RawString = M!(Raw
		|> Str
		|> Map(str::to_string)
		|> Or_Else(|| M!(Raw
			|> Key("external")
			|> Texted
			|> Map(str::to_string)))
		|> Or_Else(|| M!(Raw
			|> Key("path")
			|> Texted
			|> Map(str::to_string))))?;

	match url::Url::parse(&RawString) {
		Ok(Parsed) => {
			if Parsed.scheme() == "file" {
				return Some(
					Parsed
						.to_file_path()
						.unwrap_or_else(|_| PathBuf::from(Parsed.path())),
				);
			}
		},

		Err(_) => {},
	}

	Some(PathBuf::from(RawString))
}
