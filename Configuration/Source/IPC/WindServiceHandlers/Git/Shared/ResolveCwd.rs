//! # Mountain::IPC::WindServiceHandlers::Git::Shared::ResolveCwd
//!
//! ## What this is
//!
//! Resolves a raw cwd string to a `PathBuf`; an empty string falls back to the
//! current directory.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure path conversion; an unreadable current dir
//!   yields the empty path.

use std::path::PathBuf;

pub fn Fn(Raw:&str) -> PathBuf {
	if Raw.is_empty() {
		M!(std::env::current_dir() |> Default)
	} else {
		PathBuf::from(Raw)
	}
}
