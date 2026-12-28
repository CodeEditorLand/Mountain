//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Directory::IsUserExtensionScanPath: IsUserExtensionScanPath

/// Return `true` if the given scan path represents a user-writable extension
/// directory (i.e. where `extensions:install` drops VSIX payloads), not a
/// bundled "built-in" path that ships with the app.
/// VS Code's sidebar categorises installed extensions by `IsBuiltin`:
/// `true` appears under **Built-in**, `false` under **Installed**
/// (accessible via `@installed`). Previously this classifier was
/// hardcoded to `true` for every scan path, so user-installed VSIXes
/// showed up under Built-in and `@installed` was empty.
/// The canonical user extension root on macOS/Linux is `~/.fiddee/extensions`
/// (VS Code's equivalent is `~/.vscode/extensions`). We also honour a
/// `Lodge` override in case callers remap it.
/// Everything else - the Mountain build's own `Resources/extensions`,
/// Sky's `Static/Application/extensions`, the VS Code submodule's
/// `Dependency/.../extensions` - is treated as built-in.
pub(crate) fn Fn(DirectoryPath:&std::path::Path) -> bool {
	let Normalised = M!(Take_Ok_Or(
		DirectoryPath.canonicalize(),
		Canonical,
		_,
		DirectoryPath.to_path_buf()
	));

	// `${Lodge}` explicit override takes priority; the CLI `--extensions-dir`
	// flag maps onto the same user-scope root and wins over the environment.
	let LodgeOverride = crate::CLI::LaunchOverrides::Get()
		.ExtensionsDir
		.as_ref()
		.map(|Path| Path.to_string_lossy().into_owned())
		.or_else(|| {
			std::env::var(ExtensionScan::Environment::LodgeEnvKey::Const).ok()
		});

	match LodgeOverride {
		Some(Override) => {
			if !Override.is_empty() {
				let OverridePath = std::path::PathBuf::from(&Override);

				if Normalised
					== OverridePath.canonicalize().unwrap_or(OverridePath)
				{
					return true;
				}
			}
		},

		None => {},
	}

	// `${HOME}/.fiddee/extensions` is the default user-scope root - used by
	// `VSIXInstaller::InstallVSIX` for local VSIX drops and by the scan
	// path list in `ScanPathConfigure`. Resolved through the
	// `Utilities::FiddeeRoot` atom so the dotfile name lives in one place.

	// Canonicalise the root too: `Normalised` came from `canonicalize()`, which
	// on Windows returns a `\\?\C:\...` verbatim path; comparing it against a
	// plain `C:\...` root never matched and misclassified user extensions as
	// built-in.
	let UserRoot = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join(ExtensionScan::Path::ExtensionsDirectoryName::Const);

	if Normalised == UserRoot.canonicalize().unwrap_or(UserRoot) {
		return true;
	}

	// Legacy `${HOME}/.land/extensions`. Pre-FIDDEE installs landed here
	// (Roo Code, GitLens, rust-analyzer, etc.). `ScanPathConfigure` adds
	// this directory to the scan-path registry, but without the
	// matching classifier entry every extension found there got tagged
	// `IsBuiltin=true` and hid under "Built-in" in the sidebar - and the
	// `extensions:scanUserExtensions` IPC returned 0 entries. Treat it as
	// a user-scope root so the classifier matches the scan-path config.
	match dirs::home_dir() {
		Some(Home) => {
			let LegacyRoot = Home
				.join(ExtensionScan::Path::LegacyUserRoot::Const)
				.join(ExtensionScan::Path::ExtensionsDirectoryName::Const);

			if Normalised == LegacyRoot.canonicalize().unwrap_or(LegacyRoot) {
				return true;
			}
		},

		None => {},
	}

	false
}

use std::{cmp::Ordering, path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::{
		DTO::Type,
		ReadDirectory::Fn as ReadDirectory,
		ReadFile::Fn as ReadFile,
	},
	Probe::ExtensionScan,
};
use futures::future::join_all;
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ApplicationState::Struct as ApplicationState,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
