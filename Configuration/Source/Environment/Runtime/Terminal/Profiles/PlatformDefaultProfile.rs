//! # LibraryMountain::Environment::Runtime::Terminal::Profiles::PlatformDefaultProfile: leaf

/// Returns the platform default shell profile.
pub fn Fn(Platform:&str) -> Option<ResolvedProfile> {
	if Platform == "windows" {
		for (Executable, Name) in [
			("pwsh", "PowerShell"),
			("powershell", "Windows PowerShell"),
			("cmd", "Command Prompt"),
		] {
			if let Some(Path) = FindExecutable(Executable) {
				return Some(ResolvedProfile {
					Args:Vec::new(),
					Name:Name.to_string(),
					Path,
				});
			}
		}

		if let Ok(Comspec) = std::env::var("COMSPEC") {
			if !Comspec.is_empty() {
				return Some(ResolvedProfile {
					Args:Vec::new(),
					Name:"Command Prompt".to_string(),
					Path:Comspec,
				});
			}
		}

		return Some(ResolvedProfile {
			Args:Vec::new(),
			Name:"Command Prompt".to_string(),
			Path:"cmd.exe".to_string(),
		});
	}

	if let Ok(Shell) = std::env::var("SHELL") {
		if !Shell.is_empty() {
			return Some(ResolvedProfile {
				Args:Vec::new(),
				Name:ShellName(&Shell).to_string(),
				Path:Shell,
			});
		}
	}

	for (Executable, Name) in
		[("bash", "bash"), ("zsh", "zsh"), ("fish", "fish"), ("sh", "sh")]
	{
		if let Some(Path) = FindExecutable(Executable) {
			return Some(ResolvedProfile {
				Args:Vec::new(),
				Name:Name.to_string(),
				Path,
			});
		}
	}

	for (Candidate, Name) in [
		("/bin/bash", "bash"),
		("/bin/zsh", "zsh"),
		("/usr/bin/fish", "fish"),
		("/bin/sh", "sh"),
	] {
		if Path::new(Candidate).is_file() {
			return Some(ResolvedProfile {
				Args:Vec::new(),
				Name:Name.to_string(),
				Path:Candidate.to_string(),
			});
		}
	}

	None
}

use std::path::{Path, PathBuf};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use crate::dev_log;

use super::super::Discovery::ShellName::Fn as ShellName;
use super::super::Types::ResolvedProfile::Struct as ResolvedProfile;
use super::super::Discovery::FindExecutable::Fn as FindExecutable;
