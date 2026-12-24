//! # LibraryMountain::Environment::Runtime::Terminal::Profiles::ResolveDefaultProfile: leaf

/// Resolves the default profile from legacy shell settings, the configured
/// default profile name and platform defaults.
pub fn Fn(
	Platform:&str,

	LegacyShell:Option<&str>,

	LegacyShellArgs:Option<&[String]>,

	DefaultProfileName:Option<&str>,

	Profiles:Option<&Value>,
) -> ResolvedProfile {
	if let Some(Path) = LegacyShell.filter(|Each| !Each.is_empty()) {
		return ResolvedProfile {
			Args:LegacyShellArgs.map(|Each| Each.to_vec()).unwrap_or_default(),

			Name:ShellName(Path).to_string(),

			Path:Path.to_string(),
		};
	}

	if let Some(Name) = DefaultProfileName.filter(|Each| !Each.is_empty()) {
		if let Some(Profile) = ProfileEntry(Profiles, Name) {
			return Profile;
		}

		if let Some(Path) = ResolveNamedShell(Name) {
			return ResolvedProfile {
				Args:Vec::new(),

				Name:Name.to_string(),

				Path,
			};
		}
	}

	PlatformDefaultProfile(Platform).unwrap_or_else(|| {
		if Platform == "windows" {
			ResolvedProfile {
				Args:Vec::new(),
				Name:"Command Prompt".to_string(),
				Path:"cmd.exe".to_string(),
			}
		} else {
			ResolvedProfile {
				Args:Vec::new(),
				Name:"sh".to_string(),
				Path:"sh".to_string(),
			}
		}
	})
}

use std::path::{Path, PathBuf};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use crate::dev_log;

use super::super::Discovery::ShellName::Fn as ShellName;
use super::super::Types::ResolvedProfile::Struct as ResolvedProfile;
use super::super::Discovery::ResolveNamedShell::Fn as ResolveNamedShell;
use super::PlatformDefaultProfile::Fn as PlatformDefaultProfile;
use super::ProfileEntry::Fn as ProfileEntry;
