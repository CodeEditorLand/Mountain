//! # LibraryMountain::IPC::DevLog::IsShort::Const: cached result of the `short` trace check

/// Cached result of the `short` trace check.
pub(in crate::IPC::DevLog::Support::IsShort) static Static: OnceLock<bool> =
	OnceLock::new();

use std::sync::OnceLock;

use crate::IPC::DevLog::IsEnabled;
