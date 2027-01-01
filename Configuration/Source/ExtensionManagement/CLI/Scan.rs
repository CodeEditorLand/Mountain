//! # LibraryMountain::ExtensionManagement::CLI::Scan: installed user extensions
//!
//! ## Contract
//!
//! - `Struct`: one installed user extension read from its install directory:
//!   `ID`, `Version`, `Categories`, `Directory` and `PreRelease`.
//! - `Fn(<Root>) -> Vec<Struct>`: reads every non-hidden directory under `Root`
//!   and projects its `package.json` through the shared
//!   `VSIXInstaller::Install::BuildDescription` owner; a directory without a
//!   readable manifest is skipped with a warning; rows are sorted by
//!   identifier.
//!
//! ## Limits
//!
//! - Does not scan built-in extension roots and does not evolve NLS
//!   placeholders (the description owner is NLS-free by design).
//! - Returns an empty list when `Root` does not exist or cannot be read.

/// One installed user extension discovered on disk.
#[derive(Debug, Clone)]
pub struct CLIInstalledExtensionRow {
	/// Canonical `publisher.name` identifier.
	pub ID: String,

	/// Manifest version string.
	pub Version: String,

	/// Manifest categories (empty when the manifest declares none).
	pub Categories: Vec<String>,

	/// Install directory the row was read from.
	pub Directory: PathBuf,

	/// Whether the installed manifest declares a pre-release version.
	pub PreRelease: bool,
}

/// Discovers the installed user extensions under `Root`.
pub fn Fn(Root: &Path) -> Vec<CLIInstalledExtensionRow> {
	let mut Rows: Vec<CLIInstalledExtensionRow> = Vec::new();

	let Entries = match std::fs::read_dir(Root) {
		Ok(Entries) => Entries,

		Err(_) => return Rows,
	};

	for Entry in Entries.flatten() {
		let Ok(FileType) = Entry.file_type() else {
			continue;
		};

		if !FileType.is_dir() {
			continue;
		}

		let EntryName = Entry.file_name().to_string_lossy().into_owned();

		if EntryName.starts_with('.') {
			continue;
		}

		let Directory = Entry.path();

		let Description = match crate::ExtensionManagement::VSIXInstaller::Install::BuildDescription::Fn(&Directory) {
			Ok(Description) => Description,

			Err(Error) => {
				dev_log!(
					"extensions",

					"warn: [ExtensionCLI] skipping {} without a readable manifest: {}",

					Directory.display(),

					Error
				);

				continue;
			},
		};

		let ID = Description
			.Identifier
			.get("value")
			.and_then(Value::as_str)
			.map(str::to_string)
			.unwrap_or_else(|| {
				format!("{}.{}", Description.Publisher, Description.Name)
			});

		if ID.is_empty() || ID == "." {
			continue;
		}

		Rows.push(CLIInstalledExtensionRow {
			ID,

			Version: Description.Version.clone(),

			Categories: Description.Categories.clone().unwrap_or_default(),

			Directory,

			PreRelease: Description.PreRelease,
		});
	}

	Rows.sort_by(|Left, Right| {
		Left.ID.to_lowercase().cmp(&Right.ID.to_lowercase())
	});

	Rows
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::dev_log;
