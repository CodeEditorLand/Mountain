//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::ResolveNamedShell: leaf

use std::path::{Path, PathBuf};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use crate::dev_log;

use super::FindExecutable::Fn as FindExecutable;
/// Resolves a profile name to its executable.
pub(in crate::Environment::Runtime::Terminal) fn Fn(Name:&str) -> Option<String> {
	let Key = Name.trim().to_lowercase();

	if matches!(Key.as_str(), "command prompt" | "cmd" | "cmd.exe") {
		if let Ok(Comspec) = std::env::var("COMSPEC") {
			if !Comspec.is_empty() {
				return Some(Comspec);
			}
		}

		return FindExecutable("cmd");
	}

	let Candidates:&[&str] = match Key.as_str() {
		"powershell" | "powershell core" | "pwsh" | "pwsh.exe" => {
			if cfg!(windows) { &["pwsh", "powershell"] } else { &["pwsh"] }
		},

		"windows powershell" | "powershell.exe" => &["powershell"],

		"git bash" | "bash" | "bash.exe" => &["bash"],

		"zsh" | "zsh.exe" => &["zsh"],

		"fish" | "fish.exe" => &["fish"],

		"sh" | "sh.exe" => &["sh"],

		_ => return FindExecutable(Name),
	};

	for Candidate in Candidates {
		if let Some(Found) = FindExecutable(Candidate) {
			return Some(Found);
		}
	}

	None
}
