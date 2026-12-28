//! # LibraryMountain::Binary::Initialize::CLIParse::ResolveRecentlyOpenedTopFolder: top recent workspace
//!
//! ## Contract
//!
//! - `Fn() -> Option<PathBuf>`: reads `~/.land/workspaces/RecentlyOpened.json`,
//!   finds the first entry with `uri`, `folderUri`, `folderUri.path` or
//!   `workspace.configPath.path`, decodes a `file://` URI or Windows `/C:/`
//!   path, and returns it only when it is a directory.
//!
//! ## Limits
//!
//! - Returns `None` when the file is missing/malformed, no entry resolves, or
//!   the path is not a directory.

/// Read `~/.land/workspaces/RecentlyOpened.json`'s top workspace entry and
/// resolve it to a directory path. Mirrors the probe used by
/// `Binary/Build/Builder/WindowBuild/WindowBuild.rs::Fn` so the boot-seeded
/// workspace folder agrees with the URL the webview actually loads. Returns
/// `None` when the file is missing/malformed, the entry has no resolvable
/// path, the path doesn't exist on disk, or it isn't a directory.
pub(super) fn Fn() -> Option<PathBuf> {

	let Recent = ReadRecentlyOpened().ok()?;

	let Workspaces = M!(Recent |> Key("workspaces") |> Listed)?;

	// Same priority order as BuildInitialURL: own writer's `uri`,
	// VS Code's `folderUri`/`folderUri.path`, then `workspace.configPath.path`.

	let Raw = Workspaces.iter().find_map(
		|Entry:&serde_json::Value| -> Option<String> {
			M!(Entry
			|> Key("uri")
			|> Texted
			|> Map(str::to_string)
			|> Or_Else(|| M!(Entry
				|> Key("folderUri")
				|> Texted
				|> Map(str::to_string)))
			|> Or_Else(|| M!(Entry
				|> Key("folderUri")
				|> Child("path")
				|> Texted
				|> Map(str::to_string)))
			|> Or_Else(|| M!(Entry
				|> Key("workspace")
				|> Child("configPath")
				|> Child("path")
				|> Texted
				|> Map(str::to_string))))
		},
	)?;

	// A full `file://` URI is decoded through `URL::to_file_path` (percent
	// escapes and the Windows `/C:/...` drive form); a `folderUri.path` value
	// is a URI path, which on Windows is `/C:/...` too. A bare path passes
	// through unchanged.
	let Candidate = if Raw.starts_with("file://") {
		crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Raw)
	} else {
		#[cfg(windows)]
		{
			let Text = Raw.as_str();

			if Text.len() >= 3
				&& Text.starts_with('/')

				&& Text.as_bytes()[1].is_ascii_alphabetic()

				&& Text.as_bytes()[2] == b':'
			{
				PathBuf::from(&Text[1..])
			} else {
				PathBuf::from(&Raw)
			}
		}

		#[cfg(not(windows))]
		{
			PathBuf::from(&Raw)
		}
	};

	use crate::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Read::Fn as ReadRecentlyOpened;

	match Candidate.is_dir() {
		true => Some(Candidate),

		false => None,
	}
}

use std::path::PathBuf;
