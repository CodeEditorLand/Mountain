//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Resolve: profile root resolution
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> Result<PathBuf, String>`: returns the profile
//!   root for this launch. Precedence: the cached `UserdataDir::Base` slot
//!   (installed by `Binary::Main::AppLifecycle::Dirs::Resolve`), then the CLI
//!   `--user-data-dir` override (`CLI::LaunchOverrides::Get().ProfileDirs.UserDataDir`),
//!   then a non-empty `USER_DATA_PATH` environment value, then Tauri's
//!   `app_data_dir()`.
//! - `MUST` treat an empty or whitespace-only `USER_DATA_PATH` as unset so an
//!   empty environment value cannot collapse the profile to the current
//!   directory (mechanism: `trim().is_empty()` guard).
//! - `MUST` propagate `app_data_dir()` failures as `Err(String)` when no
//!   override is present.
//!
//! ## Limits
//!
//! - Does not create or validate the returned directory.
//! - Does not read the `--user-data-dir` CLI flag itself;
//!   `CLI::LaunchOverrides` owns the parsed value.

/// Resolves the effective Mountain profile (user data) directory.
pub fn Fn(
	ApplicationHandle: &tauri::AppHandle,
) -> Result<std::path::PathBuf, String> {
	if let Some(Directory) = super::Base::Const.get() {
		return Ok(std::path::PathBuf::from(Directory));
	}

	if let Some(Directory) = crate::CLI::LaunchOverrides::Get()
		.ProfileDirs
		.UserDataDir
		.as_ref()
	{
		return Ok(Directory.clone());
	}

	if let Some(Value) = Hosted::Environment::Read::String("USER_DATA_PATH") {
		if !Value.trim().is_empty() {
			return Ok(std::path::PathBuf::from(Value));
		}
	}

	ApplicationHandle.path().app_data_dir().map_err(|Error| Error.to_string())
}

use tauri::Manager;
