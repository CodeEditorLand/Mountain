//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::LocalData::LocalPath: resolves a URI-shaped resource string to a local path

/// Resolves a URI-shaped resource string to a local path.
pub fn Fn(Uri: &str) -> Result<std::path::PathBuf, String> {
	let Path = Uri
		.strip_prefix("file://")
		.or_else(|| Uri.strip_prefix("file:"))
		.or_else(|| Uri.strip_prefix("fiddee:"))
		.ok_or_else(|| format!("{Uri} is not a local path URI"))?;

	Ok(std::path::PathBuf::from(Path))
}
