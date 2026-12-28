//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Installer::Verify_Installer::Fn: Verify_Installer

/// Verify that `Path` is a non-empty file inside the update cache and, when a
/// `<name>.sha256` sidecar exists next to it, that its SHA-256 digest matches
/// the sidecar's first whitespace-separated token.
///
/// # Errors
///
/// Returns `Err(String)` when the path is outside the cache, is a checksum
/// sidecar or an unfinished `.partial` download, is unreadable, not a file,
/// empty, or fails the optional sidecar digest check.
pub fn Fn(Path:&Path) -> Result<(), String> {

	if !super::super::Cache::Is_Cached::Fn(Path) {
		return Err(format!(
			"update: {} is outside the update cache",

			Path.display()
		));
	}

	if Path
		.extension()
		.and_then(|Extension| Extension.to_str())
		.map(|Extension| Extension.eq_ignore_ascii_case("sha256"))
		.unwrap_or(false)

	{
		return Err(format!(
			"update: {} is a checksum sidecar, not an installer",

			Path.display()
		));
	}

	if Path
		.extension()
		.and_then(|Extension| Extension.to_str())
		.map(|Extension| Extension.eq_ignore_ascii_case("partial"))
		.unwrap_or(false)

	{
		return Err(format!(
			"update: {} is an unfinished download, not an installer",

			Path.display()
		));
	}

	let Metadata = std::fs::metadata(Path).map_err(|Error| {
		format!("update: installer {} is not readable: {Error}", Path.display())
	})?;

	if !Metadata.is_file() {
		return Err(format!("update: {} is not a file", Path.display()));
	}

	if Metadata.len() == 0 {
		return Err(format!("update: installer {} is empty", Path.display()));
	}

	let mut SidecarName =
		Path.file_name().map(|Name| Name.to_os_string()).unwrap_or_default();

	SidecarName.push(".sha256");

	let Sidecar = Path.with_file_name(SidecarName);

	if Sidecar.is_file() {
		let Text = std::fs::read_to_string(&Sidecar).map_err(|Error| {
			format!(
				"update: checksum sidecar {} is unreadable: {Error}",

				Sidecar.display()
			)
		})?;

		let Expected =
			Text.split_whitespace().next().unwrap_or("").to_ascii_lowercase();

		let Bytes = std::fs::read(Path).map_err(|Error| {
			format!(
				"update: installer {} is unreadable: {Error}",

				Path.display()
			)
		})?;

		let Actual = Hosted::Digest::Bytes::Fn(&Bytes);

		if Expected.is_empty() || Actual != Expected {
			return Err(format!(
				"update: installer {} failed SHA-256 verification \
				 (expected {}, got {})",
				Path.display(),

				Expected,

				Actual
			));
		}
	}

	Ok(())
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;
