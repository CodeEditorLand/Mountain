//! # LibraryMountain::ExtensionManagement::CLI::Install: install from VSIX or gallery
//!
//! ## Contract
//!
//! - `Fn(<Specs>, <Root>, <PreRelease>, <Force>).await -> Result<Vec<String>,
//!   String>`: installs each spec in order. A spec ending in `.vsix` is
//!   installed from disk through
//!   `VSIXInstaller::Install::InstallVSIX_WithPlatform`; every other spec is
//!   `publisher.name[@version]` and is downloaded through
//!   `Gallery::API::Download::Download_With_Options` before the same install
//!   owner.
//! - A `@prerelease` suffix selects the pre-release channel; otherwise
//!   `PreRelease` passes through as the pre-release option.
//! - `Force` overrides the already-installed (gallery) and newer-installed
//!   (VSIX) refusals; without it an already-installed identifier is reported as
//!   a line and not reinstalled, and a newer installed version refuses a
//!   downgrade.
//! - Persists `source`, `installedTimestamp` and (when requested) `preRelease`
//!   through `Enablement::Metadata::Record::Merge_Profile`, leaving any
//!   existing pinned/pre-release metadata it does not name untouched.
//! - After a successful install removes any other-version directory of the same
//!   identifier left under `Root` (`CleanupOlderVersions::Fn`), so the user
//!   extensions root keeps one directory per identifier like upstream's
//!   `.obsolete` cleanup.
//! - Refuses a failed install by returning the joined failing specs after
//!   attempting all of them (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A local `.vsix` install verifies a detached `.signature.zip` when one sits
//!   beside the VSIX (`VerifySiblingSignatureArchive`); no archive is fetched
//!   from a registry for a local VSIX.
//! - A relative `.vsix` spec resolves against the current working directory.

/// Installs the extension specs under the user extensions root.
///
/// # Errors
///
/// Returns `Failed Installing Extensions: ...` when any spec could not be
/// installed, and the gallery/download/install error text for a single failure.
pub async fn Fn(
	Specs: &[String],

	Root: &Path,

	PreRelease: bool,

	Force: bool,
) -> Result<Vec<String>, String> {
	let Installed = super::Scan::Fn(Root);

	let mut Lines: Vec<String> = Vec::new();

	let mut Failed: Vec<String> = Vec::new();

	for Spec in Specs {
		let Trimmed = Spec.trim();

		if Trimmed.is_empty() {
			Failed.push(String::from("(empty)"));

			continue;
		}

		let Outcome = if Trimmed.to_ascii_lowercase().ends_with(".vsix") {
			InstallLocal(&AbsolutePath(Trimmed), Root, &Installed, Force)
		} else {
			let (Identifier, Version, WantsPreRelease) =
				SplitGallerySpec(Trimmed, PreRelease);

			InstallGallery(
				&Identifier,
				&Version,
				WantsPreRelease,
				Root,
				&Installed,
				Force,
			)
			.await
		};

		match Outcome {
			Ok(Line) => Lines.push(Line),

			Err(Message) => {
				Lines.push(Message);

				Failed.push(Trimmed.to_string());
			},
		}
	}

	if !Failed.is_empty() {
		return Err(format!(
			"Failed Installing Extensions: {}",
			Failed.join(", ")
		));
	}

	Ok(Lines)
}

/// Installs one local `.vsix` file.
fn InstallLocal(
	VSIXPath: &Path,

	Root: &Path,

	Installed: &[super::Scan::CLIInstalledExtensionRow],

	Force: bool,
) -> Result<String, String> {
	let Manifest =
		crate::ExtensionManagement::VSIXInstaller::Archive::Read::ReadFullManifest::Fn(VSIXPath)
			.map_err(|Error| format!("Failed to read {}: {}", VSIXPath.display(), Error))?;

	let Publisher =
		Manifest.get("publisher").and_then(Value::as_str).unwrap_or("");

	let Name = Manifest.get("name").and_then(Value::as_str).unwrap_or("");

	let Version = Manifest.get("version").and_then(Value::as_str).unwrap_or("");

	let Identifier = format!("{Publisher}.{Name}");

	if !Force
		&& let Some(Existing) = Installed
			.iter()
			.find(|Row| Row.ID.eq_ignore_ascii_case(&Identifier))
		&& Hosted::ExtensionCompatibility::Version::Compare_Version::Fn(
			Version,
			&Existing.Version,
		) == Ordering::Less
	{
		return Ok(format!(
			"A newer version of extension '{Identifier}' v{} is already installed. Use --Force to downgrade to older version.",
			Existing.Version
		));
	}

	VerifySiblingSignatureArchive(VSIXPath)?;

	let Outcome =
		crate::ExtensionManagement::VSIXInstaller::Install::InstallVSIX_WithPlatform::Fn(
			VSIXPath, Root, None,
		)
		.map_err(|Error| {
			format!("Failed to install {}: {}", VSIXPath.display(), Error)
		})?;

	PersistMetadata(&Outcome.Identifier, false, false);

	CleanupOlderVersions(Root, &Outcome.Identifier, &Outcome.InstalledAt);

	Ok(format!(
		"Extension '{}' v{} was successfully installed.",
		Outcome.Identifier, Outcome.Version
	))
}

/// Downloads and installs one gallery identifier.
async fn InstallGallery(
	Identifier: &str,

	Version: &str,

	WantsPreRelease: bool,

	Root: &Path,

	Installed: &[super::Scan::CLIInstalledExtensionRow],

	Force: bool,
) -> Result<String, String> {
	if !Force
		&& let Some(Existing) =
			Installed.iter().find(|Row| Row.ID.eq_ignore_ascii_case(Identifier))
	{
		if Version.is_empty() || Version.eq_ignore_ascii_case("prerelease") {
			if Version.eq_ignore_ascii_case("prerelease") && Existing.PreRelease
			{
				return Ok(format!(
					"Extension '{Identifier}' pre-release v{} is already installed.",
					Existing.Version
				));
			}

			return Ok(format!(
				"Extension '{Identifier}' v{} is already installed. Use '--Force' to update to latest or provide '@<version>'.",
				Existing.Version
			));
		}

		if Version.eq_ignore_ascii_case(&Existing.Version) {
			return Ok(format!(
				"Extension '{Identifier}@{Version}' is already installed."
			));
		}
	}

	let mut Options =
		crate::ExtensionManagement::Gallery::Options::Query_Options::OptionsQuery_Options::default();

	Options.IncludePreRelease = WantsPreRelease;

	let RequestedVersion =
		if Version.eq_ignore_ascii_case("prerelease") { "" } else { Version };

	let URI =
		crate::ExtensionManagement::Gallery::API::Download::Download_With_Options::Fn(
			Identifier,

			RequestedVersion,

			"",

			&Options,
		)
		.await?;

	let VSIXPath =
		crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::VSIXPathFromArgs::Fn(
			std::slice::from_ref(&URI),
		)
		.ok_or_else(|| {
			format!("gallery download for '{Identifier}' returned no VSIX path")
		})?;

	let Outcome =
		crate::ExtensionManagement::VSIXInstaller::Install::InstallVSIX_WithPlatform::Fn(
			&VSIXPath, Root, None,
		)
		.map_err(|Error| format!("Failed to install '{Identifier}': {}", Error))?;

	PersistMetadata(&Outcome.Identifier, true, WantsPreRelease);

	CleanupOlderVersions(Root, &Outcome.Identifier, &Outcome.InstalledAt);

	Ok(format!(
		"Extension '{}' v{} was successfully installed.",
		Outcome.Identifier, Outcome.Version
	))
}

/// Splits `publisher.name[@version]` into its identifier, version and
/// pre-release channel flag.
fn SplitGallerySpec(Spec: &str, PreRelease: bool) -> (String, String, bool) {
	match Spec.split_once('@') {
		Some((Identifier, "prerelease")) => {
			(Identifier.to_string(), String::new(), true)
		},

		Some((Identifier, Version)) => {
			(Identifier.to_string(), Version.to_string(), PreRelease)
		},

		None => (Spec.to_string(), String::new(), PreRelease),
	}
}

/// Persists the install metadata the CLI owns; untouched fields survive.
fn PersistMetadata(Identifier: &str, IsGallery: bool, PreRelease: bool) {
	let mut Fields = Map::new();

	Fields.insert(
		"source".to_string(),
		Value::String(match IsGallery {
			true => String::from("gallery"),

			false => String::from("vsix"),
		}),
	);

	Fields.insert(
		"installedTimestamp".to_string(),
		json!(Hosted::Time::Now_Millis::Fn()),
	);

	if PreRelease {
		Fields.insert("preRelease".to_string(), Value::Bool(true));
	}

	crate::ExtensionManagement::Enablement::Metadata::Record::Merge_Profile::Fn(
		Identifier, &Fields, None,
	);
}

/// Verifies the detached VSIX signature archive that sits beside `VSIXPath`
/// when one exists (`<vsix>.signature.zip`, or `<vsix stem>.signature.zip`),
/// through `VSIXInstaller::Verify::Verify_Signature_Archive::Fn` (integrity:
/// CMS signature over `.signature.manifest` plus every package entry digest).
/// A missing archive leaves the install unverified like upstream's local VSIX
/// install; a present archive that fails verification refuses the install.
///
/// # Errors
///
/// Returns a refusal naming the archive and cause when verification fails.
fn VerifySiblingSignatureArchive(VSIXPath: &Path) -> Result<(), String> {
	let Candidates: Vec<PathBuf> = {
		let mut List: Vec<PathBuf> = Vec::new();

		if let Some(Name) = VSIXPath.file_name() {
			List.push(VSIXPath.with_file_name(format!(
				"{}.signature.zip",
				Name.to_string_lossy()
			)));
		}

		if let Some(Stem) = VSIXPath.file_stem() {
			List.push(VSIXPath.with_file_name(format!(
				"{}.signature.zip",
				Stem.to_string_lossy()
			)));
		}

		List
	};

	let Some(Archive) = Candidates.into_iter().find(|Each| Each.exists())
	else {
		return Ok(());
	};

	let Report = crate::ExtensionManagement::VSIXInstaller::Verify::Verify_Signature_Archive::Fn(
		VSIXPath,

		&Archive,
	)
	.map_err(|Error| {
		format!(
			"Signature archive {} failed verification for {}: {}",

			Archive.display(),

			VSIXPath.display(),

			Error
		)
	})?;

	dev_log!(
		"extensions",
		"[ExtensionCLI] verified signature integrity for {}: entries={} trust={:?}",
		VSIXPath.display(),
		Report.VerifiedEntries,
		Report.Trust
	);

	Ok(())
}

/// Removes every other-version directory of `Identifier` under `Root` once the
/// new install directory `Keep` is in place. Best effort: a removal failure is
/// logged, never propagated, so a successful install still reports success.
fn CleanupOlderVersions(Root: &Path, Identifier: &str, Keep: &Path) {
	let KeepName =
		Keep.file_name().map(|Name| Name.to_string_lossy().into_owned());

	for Row in super::Scan::Fn(Root) {
		if !Row.ID.eq_ignore_ascii_case(Identifier) {
			continue;
		}

		if Some(
			Row.Directory
				.file_name()
				.map(|Name| Name.to_string_lossy().into_owned()),
		) == Some(KeepName.clone())
		{
			continue;
		}

		match crate::ExtensionManagement::VSIXInstaller::Install::UninstallExtension::Fn(
			&Row.Directory,
		) {
			Ok(()) => {
				dev_log!(
					"extensions",

					"[ExtensionCLI] removed older version {} of {}",

					Row.Version,

					Row.ID
				);
			},

			Err(Error) => {
				dev_log!(
					"extensions",

					"warn: [ExtensionCLI] could not remove older version {} of {}: {}",

					Row.Version,

					Row.ID,

					Error
				);
			},
		}
	}
}

/// Resolves a relative path against the current working directory.
fn AbsolutePath(Raw: &str) -> PathBuf {
	let Path = PathBuf::from(Raw);

	if Path.is_absolute() {
		return Path;
	}

	std::env::current_dir().map(|CWD| CWD.join(&Path)).unwrap_or(Path)
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::{Map, Value, json};

use crate::dev_log;
