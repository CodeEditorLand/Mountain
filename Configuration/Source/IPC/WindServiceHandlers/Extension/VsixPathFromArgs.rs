//! Extract a filesystem path from the first arg of `extensions:install`.
//! Wind's install dialog hands us either a raw string ("file:///..." or
//! absolute path) or a Tauri-serialised `URIComponents` object; both forms
//! collapse to a single `PathBuf` here. `None` when the arg is missing,
//! malformed, or carries a non-file scheme.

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
