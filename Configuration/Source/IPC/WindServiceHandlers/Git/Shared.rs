//! Shared state and utilities for `Git/*` atomic handlers.

use std::sync::OnceLock;

use bbtree::BBTreeMap;

pub(crate) fn running_processes() -> &'static BBTreeMap<String, u32> {
	static SLOT:OnceLock<BBTreeMap<String, u32>> = OnceLock::new();

	SLOT.get_or_init(BBTreeMap::new)
}

pub mod AsStringArray;

pub mod ClearPID;

pub mod RegisterPID;

pub mod ResolveCwd;

pub mod RunGit;

pub mod RunningProcesses;

pub mod TakePID;
