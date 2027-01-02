//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::FindExecutable: resolves `Name` as an existing path or an executable on `PATH`

/// Resolves `Name` as an existing path or an executable on `PATH`.
///
/// Never spawns a process; only checks file existence.
pub fn Fn(Name: &str) -> Option<String> {
	if Name.is_empty() {
		return None;
	}

	let Candidate = Path::new(Name);

	if Candidate.is_absolute() || Name.contains('/') || Name.contains('\\') {
		return if Candidate.is_file() { Some(Name.to_string()) } else { None };
	}

	let Paths = Hosted::Environment::Read::OS("PATH")?;

	for Directory in std::env::split_paths(&Paths) {
		if Hosted::Platform::Is_Windows::Const {
			let Extensions = WindowsExecutableExtensions();

			let Lower = Name.to_lowercase();

			if Extensions.iter().any(|Ext| Lower.ends_with(Ext)) {
				let Direct = Directory.join(Name);

				if Direct.is_file() {
					return Some(Direct.to_string_lossy().into_owned());
				}
			}

			for Extension in &Extensions {
				let Direct = Directory.join(format!("{}{}", Name, Extension));

				if Direct.is_file() {
					return Some(Direct.to_string_lossy().into_owned());
				}
			}
		} else {
			let Direct = Directory.join(Name);

			if Direct.is_file() {
				return Some(Direct.to_string_lossy().into_owned());
			}
		}
	}

	None
}

use std::path::{Path, PathBuf};

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
use super::WindowsExecutableExtensions::Fn as WindowsExecutableExtensions;
