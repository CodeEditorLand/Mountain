//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Installer::Verify_Installer::Fn: Verify_Installer

/// Verify that `Path` is a non-empty file inside the update cache, that its
/// optional `<name>.sha256` sidecar matches, and that its platform code
/// signature verifies through `Common::Domain::PlatformSignature::Verify::Fn`
/// (Windows Authenticode, macOS Gatekeeper/pkgutil, Linux detached `.asc` or
/// `.sig`).
///
/// # Errors
///
/// Returns `Err(String)` when the path is outside the cache, is a checksum or
/// signature sidecar or an unfinished `.partial` download, is unreadable, not
/// a file, empty, fails the optional sidecar digest check, or fails platform
/// signature verification.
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
		.map(|Extension| {
			Extension.eq_ignore_ascii_case("sha256")

				|| Extension.eq_ignore_ascii_case("sig")

				|| Extension.eq_ignore_ascii_case("asc")
		})
		.unwrap_or(false)

	{
		return Err(format!(
			"update: {} is a verification sidecar, not an installer",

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

		let (Actual, _) = Hosted::Digest::Stream::Read(Path).map_err(|Error| {
			format!(
				"update: installer {} is unreadable: {Error}",

				Path.display()
			)
		})?;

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

	Common::Domain::PlatformSignature::Verify::Fn(
		Path,

		Common::Domain::PlatformSignature::Detect::Fn(Path),
	)?;

	Ok(())
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;
