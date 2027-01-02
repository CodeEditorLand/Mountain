//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::UpdateValue::CaptureSavedConfiguration: captures the previous user settings text when the target is `settings.json`
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <TargetArgument>) -> Option<String>`: returns the
//!   previous text of the user `settings.json` when `TargetArgument` resolves
//!   to that file, or `None` for every other path.
//! - `WireAffectsSavedConfiguration(<Environment>, <Wire>, <Arguments>) ->
//!   bool`: classifies whether a mutating file wire targets the user
//!   `settings.json` (`file:write`/`file:writeFile` argument 0,
//!   `file:move`/`file:rename`/`file:renameFileAtomic` argument 1). The
//!   `ReactorCommands` fast path consults this classification so a
//!   settings-file save falls through to the Echo arms that capture and call
//!   `NotifySavedConfiguration`, instead of completing through the native
//!   write/rename handler and skipping the reload notification.
//! - `MUST` run before the file write/rename so the previous text is still on
//!   disk; a missing settings file yields `Some(String::new())`.
//!
//! ## Limits
//!
//! - Only the user settings file (`<app-config-dir>/settings.json`) is matched;
//!   workspace and folder settings keep the renderer relay.

/// Captures the previous user settings text when the target is `settings.json`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	TargetArgument: &Value,
) -> Option<String> {
	let TargetPath = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(
		TargetArgument,
	)
	.ok()?;

	if !SamePath(&TargetPath, &SettingsPathOf(Environment)?) {
		return None;
	}

	Some(tokio::fs::read_to_string(&TargetPath).await.unwrap_or_default())
}

/// Classifies whether a mutating file wire targets the user `settings.json`.
pub(crate) fn WireAffectsSavedConfiguration(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Wire: &str,

	Arguments: &[Value],
) -> bool {
	Arguments
		.get(match Wire {
			"file:write" | "file:writeFile" => 0usize,

			"file:move" | "file:rename" | "file:renameFileAtomic" => 1usize,

			_ => return false,
		})
		.is_some_and(|Target| MatchesSettingsTarget(Environment, Target))
}

/// Whether `TargetArgument` resolves to the user `settings.json`.
fn MatchesSettingsTarget(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	TargetArgument: &Value,
) -> bool {
	let Ok(TargetPath) = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(
		TargetArgument,
	) else {
		return false;
	};

	let Some(SettingsPath) = SettingsPathOf(Environment) else {
		return false;
	};

	SamePath(&TargetPath, &SettingsPath)
}

/// The user `settings.json` path under the profile configuration root.
fn SettingsPathOf(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,
) -> Option<std::path::PathBuf> {
	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(
		&Environment.ApplicationHandle,
	)
	.ok()
	.map(|Root| Root.join("settings.json"))
}

/// Case-insensitive on Windows; exact elsewhere.
fn SamePath(Left: &str, Right: &std::path::Path) -> bool {
	let Normalize = |Text: &str| {
		let Slashed = Spatial::Path::Slash::Fn(Text);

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
