//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionZIP::Directory_To_VSIX::Fn: package an unpacked extension as VSIX

/// Packages an unpacked extension directory as a `.vsix` (entries under
/// `extension/`) under `~/.fiddee/cache/extensions/<name>.vsix` and answers its
/// file URI; the result installs through the same `VSIXInstaller` path as a
/// downloaded VSIX.
///
/// # Errors
///
/// Returns an error string when `Source` is not a directory or lacks
/// `package.json`, the cache directory or archive cannot be created, or a file
/// cannot be added.
pub fn Fn(Source:&Path) -> Result<Value, String> {

	if !Source.is_dir() {
		return Err(format!(
			"extensions:installFromLocation: {} is not a directory",

			Source.display()
		));
	}

	if !Source.join("package.json").is_file() {
		return Err(format!(
			"extensions:installFromLocation: {} has no package.json",

			Source.display()
		));
	}

	let Name = Source
		.file_name()
		.and_then(|Each| Each.to_str())
		.unwrap_or("extension")
		.to_string();

	let Directory =
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
			.join("cache")
			.join("extensions");

	std::fs::create_dir_all(&Directory).map_err(|Error| {
		format!(
			"extensions:installFromLocation: cache directory {} unavailable: \
			 {Error}",
			Directory.display()
		)
	})?;

	let Target = Directory.join(format!("{Name}.vsix"));

	let mut Writer = zip::ZipWriter::new(
		std::fs::File::create(&Target).map_err(|Error| {
			format!(
				"extensions:installFromLocation: creating {} failed: {Error}",

				Target.display()
			)
		})?,
	);

	Add_Directory(
		&mut Writer,

		Source,

		Source,

		Common::Probe::VSIX::PayloadPrefix::Const,
	)?;

	Writer.finish().map_err(|Error| {
		format!(
			"extensions:installFromLocation: finishing archive failed: {Error}"
		)
	})?;

	Ok(crate::VSCode::base::common::uri::URI::file::Fn(
		Target.to_string_lossy().to_string(),
	))
}

use std::path::Path;

use serde_json::Value;

use super::Add_Directory::Fn as Add_Directory;
