//! # LibraryMountain::Environment::Runtime::Terminal::Types::Injection: describes how a shell integration script should be injected

/// Describes how a shell integration script should be injected.
pub struct TypesInjection {
	/// Additional environment variables to set before spawning the shell.
	pub EnvironmentVariables: Vec<(String, String)>,

	/// Extra arguments to prepend to the shell's argument list.
	pub PrependArgs: Vec<String>,

	/// Extra arguments to append to the shell's argument list.
	pub AppendArgs: Vec<String>,
}

use std::path::{Path, PathBuf};

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
