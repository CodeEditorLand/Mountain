//! # LibraryMountain::ExtensionManagement::CLI::Update: update extensions
//!
//! ## Contract
//!
//! - `Fn(<Root>).await -> Result<Vec<String>, String>`: scans the installed
//!   user extensions, queries the gallery's latest compatible version for every
//!   identifier (`Gallery::API::Query::Query_Latest_Options` with `Compatible =
//!   true` and the product version), and installs every row whose version is
//!   newer than the installed one through `CLI::Install::Fn` with `Force =
//!   true` and the installed extension's pre-release channel.
//! - Reports `No extension to update` when nothing is installed or nothing is
//!   newer.
//! - Refuses a gallery query or install failure with `Err(String)`.
//!
//! ## Limits
//!
//! - A row without an `identifier.id` or a `versions[0].version` is skipped
//!   silently; the gallery owner always shapes rows for compatible requests.
//! - Does not query unpublished extensions (no identifier UUID filter is
//!   modelled).

/// Updates the installed user extensions to the latest compatible versions.
///
/// # Errors
///
/// Returns the gallery query error or the install error for a newer version.
pub async fn Fn(Root: &Path) -> Result<Vec<String>, String> {
	let Installed = super::Scan::Fn(Root);

	if Installed.is_empty() {
		return Ok(vec![String::from("No extension to update")]);
	}

	let IDs: Vec<String> = Installed.iter().map(|Row| Row.ID.clone()).collect();

	let mut Options =
		crate::ExtensionManagement::Gallery::Options::Query_Options::OptionsQuery_Options::default();

	Options.Compatible = true;

	Options.ProductVersion =
		crate::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity::Resolve(
			"version",
		)
		.unwrap_or_default();

	let Entries =
		crate::ExtensionManagement::Gallery::API::Query::Query_Latest_Options::Fn(
			&IDs, "", &Options,
		)
		.await?;

	let mut Messages: Vec<String> = Vec::new();

	for Entry in Entries {
		let Some(Identifier) = Entry
			.get("identifier")
			.and_then(|Identifier| Identifier.get("id"))
			.and_then(Value::as_str)
		else {
			continue;
		};

		let Some(NewVersion) = Entry
			.get("versions")
			.and_then(Value::as_array)
			.and_then(|Versions| Versions.first())
			.and_then(|Version| Version.get("version"))
			.and_then(Value::as_str)
		else {
			continue;
		};

		let Some(Existing) = Installed
			.iter()
			.find(|Row| Row.ID.eq_ignore_ascii_case(Identifier))
		else {
			continue;
		};

		if Hosted::ExtensionCompatibility::Version::Compare_Version::Fn(
			NewVersion,
			&Existing.Version,
		) != Ordering::Greater
		{
			continue;
		}

		let Spec = format!("{Identifier}@{NewVersion}");

		let InstalledLines =
			super::Install::Fn(&[Spec], Root, Existing.PreRelease, true)
				.await?;

		Messages.extend(InstalledLines);
	}

	if Messages.is_empty() {
		Messages.push(String::from("No extension to update"));
	}

	Ok(Messages)
}

use std::{cmp::Ordering, path::Path};

use serde_json::Value;
