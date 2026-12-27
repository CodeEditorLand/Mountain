//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Target::Current_TargetPlatform: Current_TargetPlatform

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

/// The host platform in VS Code's `TargetPlatform` spelling.
pub fn Fn() -> String {
	let OS = match Hosted::Platform::OS::Const {
		"macos" => "darwin",

		"windows" => "win32",

		Other => Other,
	};

	let Arch = match Hosted::Platform::Arch::Const {
		"aarch64" => "arm64",

		"x86_64" => "x64",

		Other => Other,
	};

	format!("{OS}-{Arch}")
}
