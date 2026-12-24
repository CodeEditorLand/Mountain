//! # LibraryMountain::Binary::Host::DebugREPL::Buffer: watcher ring accessor
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<VecDeque<String>>`: returns the watcher ring,
//!   initializing it on first use.
//!
//! ## Limits
//!
//! - In-memory only; lost on process exit.

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};

/// The watcher ring.
pub(in super::super) fn Fn() -> &'static Mutex<VecDeque<String>> {
	static Buffer:OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();

	Buffer.get_or_init(|| Mutex::new(VecDeque::new()))
}
