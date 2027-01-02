//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::UserExtensionDirectory: user extension install directory
//!
//! ## Contract
//!
//! - `Fn() -> PathBuf`: resolves the user-scope extension install directory:
//!   `--extensions-dir` or `$Lodge` (expanding a leading `~/` against `$HOME`)
//!   when set, otherwise `Utilities::Path::FiddeeRoot()/extensions`
//!   (`$HOME/.fiddee/extensions`).
//! - `MUST` always return a path, falling back to a relative
//!   `.fiddee/extensions` when no home directory is available.
//!
//! ## Limits
//!
//! - Does not create the directory or check that it exists.
//! - If the override starts with `~/` and no home directory is found, the raw
//!   value is returned unexpanded.
//! - Does not validate the override; an empty value returns an empty path.

/// Returns the user-scope extension install directory.
pub fn Fn() -> PathBuf {
	// `--extensions-dir` wins over `Lodge`, matching `ScanPathConfigure` and
	// `IsUserExtensionScanPath` so installs land in the root this launch
	// scans.
	let Override = crate::CLI::LaunchOverrides::Get()
		.ProfileDirs
		.ExtensionsDir
		.as_ref()
		.map(|Path| Path.to_string_lossy().into_owned())
		.or_else(|| {
			Hosted::Environment::Read::String(
				ExtensionScan::Environment::LodgeEnvKey::Const,
			)
		});

	match Override {
		Some(Override) => {
			match Override.strip_prefix("~/") {
				Some(Stripped) => {
					match Hosted::Environment::Home::Platform() {
						Some(HomeDirectory) => {
							return HomeDirectory.join(Stripped);
						},

						None => {},
					}
				},

				None => {},
			}

			return PathBuf::from(Override);
		},

		None => {},
	}

	FiddeeRoot().join(ExtensionScan::Path::ExtensionsDirectoryName::Const)
}

use std::path::PathBuf;

use Common::Probe::ExtensionScan;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn as FiddeeRoot;
