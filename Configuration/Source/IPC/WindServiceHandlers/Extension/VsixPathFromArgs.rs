//! # Mountain::IPC::WindServiceHandlers::Extension::VsixPathFromArgs: VSIX path extraction
//!
//! ## Contract
//!
//! - `Fn(Args) -> Option<PathBuf>`: extracts a filesystem path from `Args[0]`,
//!   accepting a string or an object with `external` or `path`; a `file:` URI
//!   is converted with `to_file_path`.
//! - Refuses a missing or malformed argument with `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not verify that the path exists or has a `.vsix` extension.
//! - Non-`file` URL schemes pass through unchanged as path text.

use std::path::PathBuf;

use serde_json::Value;

/// Returns the VSIX path named by `Args[0]`, or `None` when absent.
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
