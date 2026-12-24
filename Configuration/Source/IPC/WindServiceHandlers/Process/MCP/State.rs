//! # LibraryMountain::IPC::WindServiceHandlers::Process::MCP::State: process-wide MCP registry
//!

use std::sync::{Mutex, OnceLock};

use super::Registry;

/// The process-wide MCP registry.
pub(super) fn Fn() -> &'static Mutex<Registry::Struct> {
	static Registry:OnceLock<Mutex<Registry::Struct>> = OnceLock::new();

	Registry.get_or_init(|| Mutex::new(Registry::Struct::New()))
}
