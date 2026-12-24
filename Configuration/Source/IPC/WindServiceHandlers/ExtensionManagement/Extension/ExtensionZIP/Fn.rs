//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionZIP::Fn::Fn: zip an extension directory
//!

/// Zips the extension directory named by `Extension["location"]` and answers
/// its file URI.
///
/// # Errors
///
/// Returns an error string when the location is missing or not a directory,
/// the cache directory or archive cannot be created, or a file cannot be
/// added.
pub fn Fn(Extension:&Value) -> Result<Value, String> {
	let Source:PathBuf = Extension
		.get("location")
		.and_then(|Location| {
			crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(
				Location,
			)
			.ok()
		})
		.map(PathBuf::from)
		.ok_or_else(|| {
			String::from("extensions:zip requires an extension location")
		})?;

	if !Source.is_dir() {
		return Err(format!(
			"extensions:zip: {} is not a directory",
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
			"extensions:zip: cache directory {} unavailable: {Error}",
			Directory.display()
		)
	})?;

	let Target = Directory.join(format!("{Name}.zip"));

	let mut Writer = zip::ZipWriter::new(
		std::fs::File::create(&Target).map_err(|Error| {
			format!(
				"extensions:zip: creating {} failed: {Error}",
				Target.display()
			)
		})?,
	);

	Add_Directory(&mut Writer, &Source, &Source, "")?;

	Writer.finish().map_err(|Error| {
		format!("extensions:zip: finishing archive failed: {Error}")
	})?;

	Ok(crate::VSCode::base::common::uri::URI::file::Fn(
		Target.to_string_lossy().to_string(),
	))
}

use std::path::PathBuf;

use serde_json::Value;

use super::Add_Directory::Fn as Add_Directory;
