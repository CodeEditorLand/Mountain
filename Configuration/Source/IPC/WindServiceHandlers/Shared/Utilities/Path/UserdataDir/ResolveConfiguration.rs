//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration: configuration root resolution
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> Result<PathBuf, String>`: returns the
//!   `<root>/User` directory that directly holds user `settings.json` and
//!   `keybindings.json` (every caller joins the file name onto this result).
//!   Precedence for the profile root: the CLI `--user-data-dir` override
//!   (`CLI::LaunchOverrides::Get().ProfileDirs.UserDataDir`), then a non-empty
//!   `USER_DATA_PATH` environment value, then Tauri's `app_config_dir()`.
//! - `MUST` not consult the `UserdataDir::Base` slot so the default
//!   platform-specific `app_config_dir()` behaviour is preserved when no
//!   profile override was requested.
//! - `MUST` propagate `app_config_dir()` failures as `Err(String)` when no
//!   override is present.
//!
//! ## Limits
//!
//! - Does not create or validate the returned directory.
//! - A profile override deliberately makes configuration and data share one
//!   root, matching VS Code's `--user-data-dir` layout (`<root>/User/...`); the
//!   `User` segment is appended here so `Loading`, `InspectValue`,
//!   `UpdateConfigurationValue`, `ConstructConfigurationInitializationData` and
//!   keybinding reads all resolve the real profile files.

/// Resolves the effective user configuration directory.
pub fn Fn(
	ApplicationHandle: &tauri::AppHandle,
) -> Result<std::path::PathBuf, String> {
	let Overrides = crate::CLI::LaunchOverrides::Get();

	let Root = if let Some(Directory) = Overrides.ProfileDirs.UserDataDir.as_ref() {
		Directory.clone()
	} else if let Some(Value) =
		Hosted::Environment::Read::String("USER_DATA_PATH")
	{
		if Value.trim().is_empty() {
			ApplicationHandle
				.path()
				.app_config_dir()
				.map_err(|Error| Error.to_string())?
		} else {
			std::path::PathBuf::from(Value)
		}
	} else {
		ApplicationHandle
			.path()
			.app_config_dir()
			.map_err(|Error| Error.to_string())?
	};

	Ok(Root.join(Common::Profile::Layout::Storage::UserDir::Const))
}

use tauri::Manager;
