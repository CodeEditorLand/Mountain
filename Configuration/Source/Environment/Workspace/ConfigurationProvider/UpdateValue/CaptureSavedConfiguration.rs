//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::UpdateValue::CaptureSavedConfiguration: fn
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <TargetArgument>) -> Option<String>`: returns the
//!   previous text of the user `settings.json` when `TargetArgument` resolves
//!   to that file, or `None` for every other path.
//! - `MUST` run before the file write/rename so the previous text is still on
//!   disk; a missing settings file yields `Some(String::new())`.
//!
//! ## Limits
//!
//! - Only the user settings file (`<app-config-dir>/settings.json`) is matched;
//!   workspace and folder settings keep the renderer relay.

/// Captures the previous user settings text when the target is `settings.json`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	TargetArgument:&Value,
) -> Option<String> {
	let TargetPath = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(
		TargetArgument,
	)
	.ok()?;

	let SettingsPath =
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(
			&Environment.ApplicationHandle,
		)
		.ok()?
		.join("settings.json");

	if !SamePath(&TargetPath, &SettingsPath) {
		return None;
	}

	Some(tokio::fs::read_to_string(&TargetPath).await.unwrap_or_default())
}

/// Case-insensitive on Windows; exact elsewhere.
fn SamePath(Left:&str, Right:&std::path::Path) -> bool {
	let Normalize = |Text:&str| {
		let Slashed = Text.replace('\\', "/");

		#[cfg(target_os = "windows")]
		{
			Slashed.trim_end_matches('/').to_ascii_lowercase()
		}

		#[cfg(not(target_os = "windows"))]
		{
			Slashed.trim_end_matches('/').to_string()
		}
	};

	Normalize(Left) == Normalize(&Right.to_string_lossy())
}

use serde_json::Value;
