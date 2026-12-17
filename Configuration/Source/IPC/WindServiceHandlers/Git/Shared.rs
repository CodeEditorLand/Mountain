//! # Mountain::IPC::WindServiceHandlers::Git::Shared
//!
//! ## What this is
//!
//! Shared state and utilities for `Git/*` atomic handlers: the process-wide
//! `running_processes` registry (`OnceLock<BBTreeMap<String,u32>>`) plus
//! children `AsStringArray`, `ClearPID`, `RegisterPID`, `ResolveCwd`,
//! `RunGit`, `RunningProcesses` and `TakePID`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file plus the shared registry
//!   accessor.
//! Schema index: this file declares its children and holds no definition of its
//! own.

use std::sync::OnceLock;

use bbtree::BBTreeMap;

pub(crate) fn running_processes() -> &'static BBTreeMap<String, u32> {
	static Slot:OnceLock<BBTreeMap<String, u32>> = OnceLock::new();

	Slot.get_or_init(BBTreeMap::new)
}

pub mod AsStringArray;

pub mod ClearPID;

pub mod RegisterPID;

pub mod ResolveCwd;

pub mod RunGit;

pub mod RunningProcesses;

pub mod TakePID;
