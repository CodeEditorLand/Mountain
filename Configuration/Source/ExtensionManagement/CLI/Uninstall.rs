//! # LibraryMountain::ExtensionManagement::CLI::Uninstall: uninstall extensions
//!
//! ## Contract
//!
//! - `Fn(<Specs>, <Root>) -> Result<Vec<String>, String>`: resolves each spec to
//!   an identifier - a `publisher.name` (a trailing `@version` is dropped) or the
//!   identifier inside a `.vsix` path's manifest (`ReadFullManifest`) - finds the
//!   installed directory through `CLI::Scan`, removes it with
//!   `VSIXInstaller::Install::UninstallExtension`, and drops its persisted
//!   metadata with `Enablement::Metadata::Record::Remove`.
//! - An identifier that is not installed returns a line and is not an error
//!   (matching VS Code's uninstall message).
//! - Refuses a `.vsix` manifest read failure or a failed directory removal with
//!   `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A relative `.vsix` spec resolves against the current working directory.
//! - Does not roll back earlier successful removals when a later one fails.

/// Uninstalls the extension specs from the user extensions root.
///
/// # Errors
///
/// Returns `Failed Uninstalling Extensions: ...` when a removal fails, or the
/// manifest-read error for a `.vsix` path whose identifier cannot be read.
pub fn Fn(Specs:&[String], Root:&Path) -> Result<Vec<String>, String> {

	let Installed = super::Scan::Fn(Root);

	let mut Lines:Vec<String> = Vec::new();

	let mut Failed:Vec<String> = Vec::new();

	for Spec in Specs {
		let Trimmed = Spec.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Identifier = if Trimmed.to_ascii_lowercase().ends_with(".vsix") {
			let Manifest =
				crate::ExtensionManagement::VSIXInstaller::Archive::Read::ReadFullManifest::Fn(
					&AbsolutePath(Trimmed),
				)
				.map_err(|Error| {
					format!("Failed to read {}: {}", Trimmed, Error)
				})?;

			let Publisher = Manifest
				.get("publisher")
				.and_then(Value::as_str)
				.unwrap_or("");

			let Name = Manifest.get("name").and_then(Value::as_str).unwrap_or("");

			format!("{Publisher}.{Name}")
		} else {
			Trimmed
				.split_once('@')
				.map(|(Identifier, _)| Identifier.to_string())
				.unwrap_or_else(|| Trimmed.to_string())
		};

		let Some(Row) = Installed
			.iter()
			.find(|Row| Row.ID.eq_ignore_ascii_case(&Identifier))

		else {
			Lines.push(format!("Extension '{Identifier}' is not installed."));

			continue;
		};

		match crate::ExtensionManagement::VSIXInstaller::Install::UninstallExtension::Fn(
			&Row.Directory,
		) {
			Ok(()) => {
				crate::ExtensionManagement::Enablement::Metadata::Record::Remove::Fn(&Row.ID);

				Lines.push(format!(
					"Extension '{}' was successfully uninstalled.",

					Row.ID
				));
			},

			Err(Error) => {
				Lines.push(format!(
					"Failed to uninstall '{}': {}",

					Row.ID, Error
				));

				Failed.push(Row.ID.clone());
			},
		}
	}

	if !Failed.is_empty() {
		return Err(format!(
			"Failed Uninstalling Extensions: {}",

			Failed.join(", ")
		));
	}

	Ok(Lines)
}

/// Resolves a relative path against the current working directory.
fn AbsolutePath(Raw:&str) -> PathBuf {

	let Path = PathBuf::from(Raw);

	if Path.is_absolute() {
		return Path;
	}

	std::env::current_dir()
		.map(|CWD| CWD.join(&Path))
		.unwrap_or(Path)
}

use std::path::{Path, PathBuf};

use serde_json::Value;
