//! # LibraryMountain::IPC::ReactorConformance::Providers::Support::DropFlag: drop flag guard for provider futures
//!
//! ## Contract
//!
//! - `Struct(Flag)` owns `Flag`; dropping the guard stores `true` into it.
//!
//! ## Limits
//!
//! - The guard only records the drop; it does not cancel any future itself.

/// Sets a flag when the provider future is dropped.
pub struct Struct(pub Arc<AtomicBool>);

impl Drop for Struct {
	fn drop(&mut self) { self.0.store(true, Ordering::SeqCst); }
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};
