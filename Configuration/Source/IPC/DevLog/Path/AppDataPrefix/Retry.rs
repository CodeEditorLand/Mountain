//! # LibraryMountain::IPC::DevLog::Path::AppDataPrefix::Retry: guard allowing retries until the first successful resolution

/// Guard allowing retries until the first successful resolution.
pub(in crate::IPC::DevLog::Output::Path::AppDataPrefix) static Static: Mutex<
	bool,
> = Mutex::new(true);

use std::sync::{Mutex, OnceLock};
