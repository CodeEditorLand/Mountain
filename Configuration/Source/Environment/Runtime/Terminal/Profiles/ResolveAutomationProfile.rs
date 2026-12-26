//! # LibraryMountain::Environment::Runtime::Terminal::Profiles::ResolveAutomationProfile: leaf

/// Resolves the automation profile, falling back to the default profile.
pub fn Fn(
	Automation:Option<&Value>,

	Default:&ResolvedProfile,
) -> ResolvedProfile {

	if let Some(Value::Object(Object)) = Automation {
		if let Some(Path) = Object
			.get("path")
			.and_then(Value::as_str)
			.filter(|Each| !Each.is_empty())

		{
			return ResolvedProfile {
				Args:StringArrayOf(Object.get("args")),

				Name:Object
					.get("name")
					.and_then(Value::as_str)
					.unwrap_or("Automation")
					.to_string(),

				Path:Path.to_string(),
			};
		}
	}

	Default.clone()
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use tauri::{AppHandle, Manager};

use crate::dev_log;

use super::{
	super::Types::ResolvedProfile::Struct as ResolvedProfile,
	StringArrayOf::Fn as StringArrayOf,
};
