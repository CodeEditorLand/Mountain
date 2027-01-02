//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install::InstallVSIX_WithPlatform: InstallVSIX_WithPlatform

/// Open `VSIXPath` and install its payload under `InstallRoot` for one target
/// platform. See `InstallVSIX`; a concrete platform selects the
/// `<publisher>.<name>-<version>-<platform>` directory and is stamped on the
/// returned description.
///
/// # Errors
///
/// Same as `InstallVSIX`.
pub fn Fn(
	VSIXPath: &Path,

	InstallRoot: &Path,

	TargetPlatform: Option<&str>,
) -> Result<
	InstallOutcome::ContractInstallOutcome,
	InstallError::ContractInstallError,
> {
	M!(Guard(
		VSIXPath.exists(),
		InstallError::ContractInstallError::SourceMissing(
			VSIXPath.to_path_buf()
		)
	));

	let Facts = ReadManifestFacts::Fn(VSIXPath)?;

	let Platform = TargetPlatform
		.and_then(Hosted::ExtensionCompatibility::TargetPlatform::Normalize_Target_Platform::Fn)
		.or_else(|| Platform_From_VSIX_Name::Fn(VSIXPath));

	let Base = match &Platform {
		Some(Platform) => {
			format!(
				"{}.{}-{}-{}",
				Facts.Publisher, Facts.Name, Facts.Version, Platform
			)
		},

		None => {
			format!("{}.{}-{}", Facts.Publisher, Facts.Name, Facts.Version)
		},
	};

	let InstalledAt = InstallRoot.join(Base.as_str());

	let Identifier = format!("{}.{}", Facts.Publisher, Facts.Name);

	// Idempotent reinstall: if the target directory already holds the same
	// <publisher>.<name>-<version>, skip extraction and surface the existing
	// install as a success. Reading the on-disk manifest handles the edge
	// case where the directory was left in a half-written state by an earlier
	// crash - BuildDescription will Err, and we fall through to re-extract.
	if InstalledAt.exists() {
		match BuildDescription::Fn(&InstalledAt) {
			Ok(mut Description) => {
				Description.TargetPlatform =
					Platform.clone().or(Description.TargetPlatform);

				// Retroactively heal exec bits on existing installs. Older
				// VSIX installs predating the magic-number / bin-path
				// promotion left native binaries (rust-analyzer's
				// `server/rust-analyzer`, openai.chatgpt's
				// `bin/<triple>/codex`, etc.) at 0o644 - the extension's
				// own `child_process.spawn(...)` then fails with EACCES
				// even though the file is intact on disk. Walk the install
				// tree once and chmod +x anything matching the same
				// heuristic ExtractPayload uses for fresh installs.
				#[cfg(unix)]
				HealExecutableBits::Fn(&InstalledAt);

				dev_log!(
					"extensions",
					"[VSIXInstaller] Reinstall no-op - '{}' v{} already \
					 present at {}",
					Identifier,
					Facts.Version,
					InstalledAt.display()
				);

				SweepStaleSiblings::Fn(
					InstallRoot,
					&Base,
					std::time::Duration::from_secs(3600),
				);

				return Ok(InstallOutcome::ContractInstallOutcome {
					Description,
					Identifier,
					InstalledAt,
					Version: Facts.Version,
				});
			},

			Err(_) => {},
		}

		// Corrupt / partial previous install - replace it with the staged
		// payload below once extraction succeeds.
		dev_log!(
			"extensions",
			"[VSIXInstaller] Existing install at {} is unreadable - \
			 reinstalling through a staging directory",
			InstalledAt.display()
		);
	}

	CreateParent::Fn(&InstalledAt)?;

	// Extract into a sibling staging directory and validate the staged
	// manifest before touching the real install. A corrupt archive, a
	// zip-slip entry or an unreadable manifest therefore leaves an existing
	// install (including one that failed the early parse) untouched.
	let Staging = InstallRoot.join(Sibling_Name::Fn(&Base, "staging"));

	let _ = fs::remove_dir_all(&Staging);

	if let Err(Error) = ExtractPayload::Fn(VSIXPath, &Staging) {
		let _ = fs::remove_dir_all(&Staging);

		return Err(Error);
	}

	if let Err(Error) = BuildDescription::Fn(&Staging) {
		let _ = fs::remove_dir_all(&Staging);

		return Err(Error);
	}

	let Backup = match InstalledAt.exists() {
		true => Some(InstallRoot.join(Sibling_Name::Fn(&Base, "backup"))),

		false => None,
	};

	if let Some(BackupPath) = &Backup {
		if let Err(Error) = fs::rename(&InstalledAt, BackupPath) {
			let _ = fs::remove_dir_all(&Staging);

			return Err(InstallError::ContractInstallError::FilesystemIO(
				Error.to_string(),
			));
		}
	}

	if let Err(Error) = fs::rename(&Staging, &InstalledAt) {
		if let Some(BackupPath) = &Backup {
			if let Err(Rollback) = fs::rename(BackupPath, &InstalledAt) {
				dev_log!(
					"extensions",
					"error: [VSIXInstaller] restoring backup {} failed: \
					 {Rollback}",
					BackupPath.display()
				);
			}
		}

		let _ = fs::remove_dir_all(&Staging);

		return Err(InstallError::ContractInstallError::FilesystemIO(
			Error.to_string(),
		));
	}

	let mut Description = match BuildDescription::Fn(&InstalledAt) {
		Ok(Description) => Description,

		Err(Error) => {
			// The staged manifest parsed, so this should be unreachable in
			// practice; restore the previous install if it existed.
			let _ = fs::remove_dir_all(&InstalledAt);

			if let Some(BackupPath) = &Backup {
				if let Err(Rollback) = fs::rename(BackupPath, &InstalledAt) {
					dev_log!(
						"extensions",
						"error: [VSIXInstaller] restoring backup {} failed: \
						 {Rollback}",
						BackupPath.display()
					);
				}
			}

			return Err(Error);
		},
	};

	Description.TargetPlatform =
		Platform.clone().or(Description.TargetPlatform);

	if let Some(BackupPath) = &Backup {
		// The replaced path is normally a directory, but a corrupt install
		// slot can be a regular file; remove either shape so a backup never
		// lingers until the stale sweep.
		Remove_Path::Fn(BackupPath);
	}

	// A crash between the staging rename and the backup cleanup can leave a
	// hidden `.{Base}.backup-*` or `.{Base}.staging-*` sibling behind. Sweep
	// leftovers older than one hour so concurrent installs keep their rollback
	// window while stale directories do not accumulate forever.
	SweepStaleSiblings::Fn(
		InstallRoot,
		&Base,
		std::time::Duration::from_secs(3600),
	);

	dev_log!(
		"extensions",
		"[VSIXInstaller] Installed '{}' v{} at {}",
		Identifier,
		Facts.Version,
		InstalledAt.display()
	);

	Ok(InstallOutcome::ContractInstallOutcome {
		Description,
		Identifier,
		InstalledAt,
		Version: Facts.Version,
	})
}

use std::{
	fs::{self, File},
	io::{self, Read},
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;
use zip::ZipArchive;
use Common::Probe::VSIX::{ManifestEntry, PayloadPrefix};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::VSIXInstaller::{
		Archive::{
			Extract::{ExtractPayload, Platform_From_VSIX_Name, Sibling_Name},
			Read::ReadManifestFacts,
		},
		Contract::{InstallError, InstallOutcome},
		Install::{
			BuildDescription,
			CreateParent,
			HealExecutableBits,
			Remove_Path,
			SweepStaleSiblings,
		},
	},
	dev_log,
};
