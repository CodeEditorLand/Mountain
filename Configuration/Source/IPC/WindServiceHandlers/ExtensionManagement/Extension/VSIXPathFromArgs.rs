//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::VSIXPathFromArgs: VSIX path extraction
//!
//! ## Contract
//!
//! - `Fn(Args) -> Option<PathBuf>`: extracts a filesystem path from `Args[0]`,
//!   accepting a string or an object with `external`, `path` or `fsPath`; a
//!   `file:` URI, a Windows URI path (`/C:/...`) and a native path all go
//!   through `file::ToPath`.
//! - Refuses a missing or malformed argument with `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not verify that the path exists or has a `.vsix` extension.
//! - Non-`file` URL schemes pass through unchanged as path text.

/// Returns the VSIX path named by `Args[0]`, or `None` when absent.
pub fn Fn(Args: &[Value]) -> Option<PathBuf> {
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
			|> Map(str::to_string)))
		|> Or_Else(|| M!(Raw
			|> Key("fsPath")
			|> Texted
			|> Map(str::to_string))))?;

	Some(crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&RawString))
}

use std::path::PathBuf;

use serde_json::Value;
