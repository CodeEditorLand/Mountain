//! # Mountain::IPC::DevLog::AliasPath: `$APP` path compression
//!
//! ## What this is
//!
//! Replaces the long Tauri app-data prefix with `$APP` so `Trace=short` lines
//! stay readable; passes input through unchanged when no prefix is known.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure string substitution.

use crate::IPC::DevLog::AppDataPrefix;

pub fn Fn(Input:&str) -> String {
	match AppDataPrefix::Fn() {
		Some(Prefix) => Input.replace(Prefix, "$APP"),

		None => Input.to_string(),
	}
}
