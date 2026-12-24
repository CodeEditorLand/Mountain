//! # LibraryMountain::Binary::Build::Builder::WindowBuild::FolderQuery: recent-folder query
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns `folder=<encoded>` from `RecentlyOpened.json` when
//!   the path resolves to a directory, else `""`.
//!
//! ## Limits
//!
//! - Reads only the first resolvable workspace entry.

use crate::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Read::Fn as ReadRecentlyOpened;

/// Builds the recent-folder query (`folder=<encoded>`), or `""` when
/// `~/.fiddee/workspaces/RecentlyOpened.json` has no entry for the previous
/// session's workspace, the file is missing/malformed, or the path is not a
/// directory.
///
/// The returned string is already URL-encoded and safe to feed to
/// `Route::Url::Initial_URL::Fn`.
pub(super) fn Fn() -> String {
	let Recent =
		M!(Take_Ok_Or(ReadRecentlyOpened(), Value, _, return String::new()));

	let Workspaces = match M!(Recent |> Key("workspaces") |> Listed) {
		Some(Array) if !Array.is_empty() => Array,

		_ => return String::new(),
	};

	// VS Code's Recently-Opened record can store the folder under a few
	// different shapes depending on whether the entry came from the
	// extension host, the workbench, or a `$deltaWorkSpaceFolders`
	// broadcast. Probe them in the same priority order the workbench
	// itself uses in `getRecentlyOpenedWorkSpaces`.
	let Probe = |Entry:&serde_json::Value| -> Option<String> {
		// Mountain's own writer emits `{ uri: "file://...", label }` (see
		// `RecentlyOpened.json` on a freshly closed window). VS Code's
		// historical `folderUri` / `workspace.configPath` shapes are kept
		// as fallbacks so imported profiles and third-party writers keep
		// working.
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
	};

	let FolderPath = M!(Take_Some_Or(
		Workspaces.iter().find_map(Probe),
		Path,
		return String::new()
	));

	// Decode the recorded value to a native path: a full `file://` URI (or a
	// `folderUri.path` URI path) is URI syntax, and on Windows `/C:/...` is
	// not a filesystem path. The workbench receives a plain native path and
	// stringifies it into a `file:` URI itself; leaving the scheme in doubles
	// up and breaks the URL-decode on the other side.
	let NativePath:std::path::PathBuf = if FolderPath.starts_with("file://") {
		crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&FolderPath)
	} else {
		#[cfg(windows)]
		{
			let Text = FolderPath.as_str();

			if Text.len() >= 3
				&& Text.starts_with('/')
				&& Text.as_bytes()[1].is_ascii_alphabetic()
				&& Text.as_bytes()[2] == b':'
			{
				std::path::PathBuf::from(&Text[1..])
			} else {
				std::path::PathBuf::from(&FolderPath)
			}
		}

		#[cfg(not(windows))]
		{
			std::path::PathBuf::from(&FolderPath)
		}
	};

	// RecentlyOpened.json stores workspace URIs with a trailing slash
	// (`file:///Volumes/.../Mountain/`). Drop it before encoding into
	// the URL so the workbench-side `URI.revive({ scheme: "file",
	// path: <param> })` produces a folder URI that matches the
	// workbench's own `URI.from(<file>)` results - which never carry
	// a trailing slash on the parent directory. The mismatch caused
	// `IUriIdentityService.extUri.relativePath` to return absolute
	// paths and breadcrumbs / quick-pick / Problems-panel labels to
	// render absolute `/Volumes/<vol>/...` paths instead of the
	// workspace-relative short form. Preserve a filesystem root itself.
	let NativeText = NativePath.to_string_lossy().into_owned();

	let Trimmed = NativeText.trim_end_matches(|C:char| C == '/' || C == '\\');

	let Normalised = if Trimmed.is_empty() || NativePath.parent().is_none() {
		NativeText
	} else {
		Trimmed.to_string()
	};

	if !std::path::Path::new(&Normalised).is_dir() {
		return String::new();
	}

	url::form_urlencoded::Serializer::new(String::new())
		.append_pair("folder", &Normalised)
		.finish()
}
