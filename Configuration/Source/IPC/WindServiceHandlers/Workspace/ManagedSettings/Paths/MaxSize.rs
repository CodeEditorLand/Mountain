//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Paths::MaxSize::Const: MaxSize
//!

/// Upper bound on the size of `managed-settings.json` read into the process.
pub const Const:u64 = 1024 * 1024;

use std::path::PathBuf;
