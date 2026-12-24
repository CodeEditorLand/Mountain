//! # LibraryMountain::ProcessManagement::CocoonManagement::State::LastExit: recorded child exit
//!
//! ## Contract
//!
//! - `Const`: the last observed exit of the Cocoon child: `(code, signal)`.
//!
//! ## Limits
//!
//! - Poisoned-lock recovery returns the inner guard; the value is in memory
//!   only.

/// The last observed exit of the Cocoon child: `(code, signal)`.
pub(in super::super::super) static Const:std::sync::Mutex<Option<(Option<i32>, Option<String>)>> =
	std::sync::Mutex::new(None);
