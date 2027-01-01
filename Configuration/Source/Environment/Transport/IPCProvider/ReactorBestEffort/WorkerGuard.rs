//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::WorkerGuard: release a lane on worker exit
//!
//! ## Contract
//!
//! - A `WorkerGuard` MUST call `Proactor::release_worker` for its sidecar when
//!   dropped, whether the worker returned normally or unwound.
//!
//! ## Limits
//!
//! - Internal RAII helper only; it holds an `Arc` to the proactor for the
//!   lifetime of the worker task.

use std::sync::Arc;

use super::{Proactor, Transport};

/// RAII guard that releases a sidecar lane when its worker task ends.
pub(super) struct WorkerGuard<T: Transport> {
	/// The proactor that owns the lane.
	proactor: Arc<Proactor<T>>,

	/// The sidecar lane owned by the worker.
	sidecar: String,
}

impl<T: Transport> WorkerGuard<T> {
	/// Build a guard for the worker draining `sidecar`.
	pub(super) fn new(proactor: Arc<Proactor<T>>, sidecar: String) -> Self {
		Self { proactor, sidecar }
	}
}

impl<T: Transport> Drop for WorkerGuard<T> {
	fn drop(&mut self) { self.proactor.release_worker(&self.sidecar); }
}
