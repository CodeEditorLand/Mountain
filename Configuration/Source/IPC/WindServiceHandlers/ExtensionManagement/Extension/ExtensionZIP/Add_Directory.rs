//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionZIP::Add_Directory: recursively add files to a zip

/// Recursively adds files under `Directory` to the zip, stripping `Prefix`
/// and prepending `Name_Prefix` to every entry name (empty for a plain zip,
/// `extension/` for a `.vsix` payload). Entries are visited in sorted name
/// order so the archive is byte-deterministic across filesystems.
pub(super) fn Fn(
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
			Hosted::Path::Slash::Fn(
				&Path
					.strip_prefix(Prefix)
					.map_err(|Error| {
						format!("extensions:zip: strip prefix failed: {Error}")
					})?
					.to_string_lossy()
			)
		);

		match Entry.file_type() {
			Ok(Kind) if Kind.is_dir() => {
				Fn(Writer, &Path, Prefix, Name_Prefix)?;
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

use std::{
	io::Write,
	path::{Path, PathBuf},
};
