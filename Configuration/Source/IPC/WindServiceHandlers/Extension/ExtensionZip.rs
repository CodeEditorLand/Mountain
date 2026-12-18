//! # Mountain::IPC::WindServiceHandlers::Extension::ExtensionZip
//!
//! ## What this is
//!
//! Wire method `extensions:zip(extension) -> URI`: archives the installed
//! extension directory (the `location` of an `ILocalExtension`) into a zip
//! under `~/.fcd/cache/extensions/<name>.zip` and answers its `file://` URI
//! component.
//!
//! ## Why it exists
//!
//! The workbench's extension-management channel client calls `extensions:zip`
//! to package an installed extension (profile export, copy between profiles);
//! without it the call fell through as an unknown command.
//!
//! ## What it refuses
//!
//! - A missing or non-directory `location`: an error naming the step.
//! - A read/write failure while walking: the error is returned, never a
//!   truncated archive reported as success.

use std::{
	io::Write,
	path::{Path, PathBuf},
};

use serde_json::Value;

/// Recursively add `Directory` under `Prefix` in the archive; `Name_Prefix`
/// is prepended to every entry name (empty for a plain zip, `extension/` for
/// a `.vsix` payload).
fn Add_Directory(
	Writer:&mut zip::ZipWriter<std::fs::File>,

	Directory:&Path,

	Prefix:&Path,

	Name_Prefix:&str,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(Directory).map_err(|Error| {
		format!(
			"extensions:zip: reading {} failed: {Error}",
			Directory.display()
		)
	})?;

	for Entry in Entries {
		let Entry = Entry.map_err(|Error| {
			format!("extensions:zip: entry failed: {Error}")
		})?;

		let Path = Entry.path();

		let Relative = Path.strip_prefix(Prefix).map_err(|Error| {
			format!("extensions:zip: strip prefix failed: {Error}")
		})?;

		let Name = format!(
			"{Name_Prefix}{}",
			Relative.to_string_lossy().replace('\\', "/")
		);

		match Entry.file_type() {
			Ok(Kind) if Kind.is_dir() => {
				Add_Directory(Writer, &Path, Prefix, Name_Prefix)?;
			},

			Ok(Kind) if Kind.is_file() => {
				let Options = zip::write::SimpleFileOptions::default()
					.compression_method(zip::CompressionMethod::Deflated);

				Writer.start_file(&Name, Options).map_err(|Error| {
					format!("extensions:zip: start_file failed: {Error}")
				})?;

				let Bytes = std::fs::read(&Path).map_err(|Error| {
					format!(
						"extensions:zip: reading {} failed: {Error}",
						Path.display()
					)
				})?;

				Writer.write_all(&Bytes).map_err(|Error| {
					format!("extensions:zip: writing {} failed: {Error}", Name)
				})?;
			},

			_ => {},
		}
	}

	Ok(())
}

/// Zip the extension whose `location` `Extension` names; answer its file URI.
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

	let File = std::fs::File::create(&Target).map_err(|Error| {
		format!("extensions:zip: creating {} failed: {Error}", Target.display())
	})?;

	let mut Writer = zip::ZipWriter::new(File);

	Add_Directory(&mut Writer, &Source, &Source, "")?;

	Writer.finish().map_err(|Error| {
		format!("extensions:zip: finishing archive failed: {Error}")
	})?;

	Ok(crate::IPC::URIComponents::FromFilePath::Fn(
		Target.to_string_lossy().to_string(),
	))
}

/// Package an unpacked extension directory as a `.vsix` (entries under
/// `extension/`) under `~/.fcd/cache/extensions/<name>.vsix` and answer its
/// file URI; the result installs through the same `VsixInstaller` path as a
/// downloaded VSIX.
pub fn Directory_To_Vsix(Source:&Path) -> Result<Value, String> {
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

	let File = std::fs::File::create(&Target).map_err(|Error| {
		format!(
			"extensions:installFromLocation: creating {} failed: {Error}",
			Target.display()
		)
	})?;

	let mut Writer = zip::ZipWriter::new(File);

	Add_Directory(&mut Writer, Source, Source, "extension/")?;

	Writer.finish().map_err(|Error| {
		format!(
			"extensions:installFromLocation: finishing archive failed: {Error}"
		)
	})?;

	Ok(crate::IPC::URIComponents::FromFilePath::Fn(
		Target.to_string_lossy().to_string(),
	))
}
