//! # Mountain::IPC::WindServiceHandlers::Extension::ExtensionZIP: extension zip and VSIX packaging
//!
//! ## Contract
//!
//! - `Fn(Extension) -> Result<Value, String>`: zips the directory at
//!   `Extension["location"]` into `~/.fcd/cache/extensions/<name>.zip` and
//!   answers its `file://` URI component.
//! - `Directory_To_VSIX(Source) -> Result<Value, String>`: packages an unpacked
//!   extension directory under `extension/` into
//!   `~/.fcd/cache/extensions/<name>.vsix` and answers its `file://` URI.
//! - `MUST` fail rather than return a truncated archive on a read or write
//!   error (mechanism: `Result`).
//! - Refuses a missing or non-directory location and a missing `package.json`
//!   in `Directory_To_VSIX` with error strings (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - Does not delete or invalidate an existing archive with the same name.
//! - Omits empty directories and file metadata beyond names and bytes.
//!
//! Cohesive mechanism: Add_Directory, Fn and Directory_To_VSIX share archive
//! construction; splitting would duplicate directory walking.

use std::{
	io::Write,
	path::{Path, PathBuf},
};

use serde_json::Value;

/// Recursively adds files under `Directory` to the zip, stripping `Prefix`
/// and prepending `Name_Prefix` to every entry name (empty for a plain zip,
/// `extension/` for a `.vsix` payload). Entries are visited in sorted name
/// order so the archive is byte-deterministic across filesystems.
fn Add_Directory(
	Writer:&mut zip::ZipWriter<std::fs::File>,

	Directory:&Path,

	Prefix:&Path,

	Name_Prefix:&str,
) -> Result<(), String> {
	// `read_dir` yields filesystem order; sort by name so the archive's entry
	// order is deterministic across filesystems and platforms.
	let mut Entries:Vec<std::fs::DirEntry> = std::fs::read_dir(Directory)
		.map_err(|Error| {
			format!(
				"extensions:zip: reading {} failed: {Error}",
				Directory.display()
			)
		})?
		.collect::<Result<Vec<_>, _>>()
		.map_err(|Error| format!("extensions:zip: entry failed: {Error}"))?;

	Entries.sort_by_key(|Entry| Entry.file_name());

	for Entry in Entries {
		let Path = Entry.path();

		let Name = format!(
			"{Name_Prefix}{}",
			Path.strip_prefix(Prefix)
				.map_err(|Error| {
					format!("extensions:zip: strip prefix failed: {Error}")
				})?
				.to_string_lossy()
				.replace('\\', "/")
		);

		match Entry.file_type() {
			Ok(Kind) if Kind.is_dir() => {
				Add_Directory(Writer, &Path, Prefix, Name_Prefix)?;
			},

			Ok(Kind) if Kind.is_file() => {
				Writer
					.start_file(
						&Name,
						zip::write::SimpleFileOptions::default()
							.compression_method(
								zip::CompressionMethod::Deflated,
							),
					)
					.map_err(|Error| {
						format!("extensions:zip: start_file failed: {Error}")
					})?;

				Writer
					.write_all(&std::fs::read(&Path).map_err(|Error| {
						format!(
							"extensions:zip: reading {} failed: {Error}",
							Path.display()
						)
					})?)
					.map_err(|Error| {
						format!(
							"extensions:zip: writing {} failed: {Error}",
							Name
						)
					})?;
			},

			_ => {},
		}
	}

	Ok(())
}

/// Zips the extension directory named by `Extension["location"]` and answers
/// its file URI.
///
/// # Errors
///
/// Returns an error string when the location is missing or not a directory,
/// the cache directory or archive cannot be created, or a file cannot be
/// added.
pub fn Fn(Extension:&Value) -> Result<Value, String> {
	let Location = Extension
		.get("location")
		.and_then(|Location| {
			match Location {
				Value::String(Path) => Some(Path.clone()),

				Other => {
					Other
						.get("path")
						.and_then(Value::as_str)
						.map(str::to_string)
				},
			}
		})
		.ok_or_else(|| {
			String::from("extensions:zip requires an extension location")
		})?;

	let Source = PathBuf::from(&Location);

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
		crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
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

	Ok(crate::IPC::URIComponents::FromFilePath::Fn(
		Target.to_string_lossy().to_string(),
	))
}

/// Packages an unpacked extension directory as a `.vsix` (entries under
/// `extension/`) under `~/.fcd/cache/extensions/<name>.vsix` and answers its
/// file URI; the result installs through the same `VSIXInstaller` path as a
/// downloaded VSIX.
///
/// # Errors
///
/// Returns an error string when `Source` is not a directory or lacks
/// `package.json`, the cache directory or archive cannot be created, or a file
/// cannot be added.
pub fn Directory_To_VSIX(Source:&Path) -> Result<Value, String> {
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
		crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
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
		Common::Probe::VSIX::PayloadPrefix,
	)?;

	Writer.finish().map_err(|Error| {
		format!(
			"extensions:installFromLocation: finishing archive failed: {Error}"
		)
	})?;

	Ok(crate::IPC::URIComponents::FromFilePath::Fn(
		Target.to_string_lossy().to_string(),
	))
}
