//! # Mountain::IPC::WindServiceHandlers::Terminal::LocalPTYGetEnvironment
//!
//! ## What this is
//!
//! Snapshots the Mountain process environment as a map, inherited by every PTY
//! spawned through `TerminalCreate`; includes keys merged by
//! `EnhanceShellEnvironment` at boot so a Finder-launched `.app` exposes the
//! user's shell PATH/NVM_DIR/HOMEBREW_PREFIX to terminals it spawns.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the full environment.

use std::collections::HashMap;

use serde_json::{Value, json};

pub async fn Fn() -> Result<Value, String> {
	let Environment:HashMap<String, String> = std::env::vars().collect();

	Ok(json!(Environment))
}
