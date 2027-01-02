//! # LibraryMountain::IPC::DevLog::Path::AppDataPrefix::Resolved: two-phase resolution
//!
//! - `Resolved` is set permanently once we find a real prefix.
//! - `Retry` records whether resolution may still be attempted; a miss leaves
//!   it true so later writes retry after Tauri has created the directory,
//!   rather than caching None forever and routing all logs to /tmp.

/// Cached resolved app-data prefix; set once a matching directory is found.
pub(in crate::IPC::DevLog::Output::Path::AppDataPrefix) static Static:
	OnceLock<String> = OnceLock::new();

use std::sync::{Mutex, OnceLock};

use crate::IPC::DevLog::Path::AppDataPrefix::{
	Resolved::Static as Resolved,
	Retry::Static as Retry,
};
