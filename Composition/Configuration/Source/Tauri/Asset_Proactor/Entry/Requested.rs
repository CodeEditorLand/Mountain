//! # MountainComposition::Tauri::Asset_Proactor::Entry::Requested: whether the opt-in asset proactor is requested

/// Whether the opt-in asset proactor is requested (`LAND_REACTOR_ASSETS`
/// truthy: `1`, `true`, `on`, `yes` or `enabled`). Off by default, so the
/// synchronous loop stays the default path.
pub fn Fn() -> bool {
	Hosted::Environment::Read::String(Gate_Env::Const)
		.is_some_and(|Value| Hosted::Text::Truthy::Fn(&Value))
}

use crate::Tauri::Asset_Proactor::Entry::Gate_Env;
