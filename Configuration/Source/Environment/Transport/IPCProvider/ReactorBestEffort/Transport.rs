//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Transport: delivery port
//!
//! ## Contract
//!
//! - `is_connected(&sidecar)` MUST report whether the sidecar is currently
//!   connected; the proactor calls it before each delivery attempt.
//! - `deliver(job)` MUST attempt one delivery and return `Ok(())` or a
//!   transport error; it MUST be cancel-safe only in the sense that the
//!   proactor awaits it to completion.
//! - `enqueue_offline(job)` MUST hand a job for a disconnected sidecar to the
//!   existing offline queue and return that queue's depth.
//! - `is_retryable(error)` MUST classify errors where nothing was sent as
//!   retryable; permanent and ambiguous errors MUST return false.
//! - `note_gap(gap)` MAY observe a recorded gap for logging; the default is a
//!   no-op.
//!
//! ## Limits
//!
//! - A trait only; the production implementation is `VineTransport` and tests
//!   use an in-memory double.
//! - `deliver` owns the job so retries can clone it; the proactor never
//!   inspects the payload.

use std::future::Future;

use super::{Gap, Job};

/// The delivery port the notification proactor drives.
pub trait Transport: Send + Sync + 'static {
	/// The transport error type.
	type Error: std::fmt::Display + Send + 'static;

	/// Whether the named sidecar is currently connected.
	fn is_connected(&self, sidecar: &str) -> bool;

	/// Attempt one delivery of `job`.
	fn deliver(
		&self,

		job: Job,
	) -> impl Future<Output = Result<(), Self::Error>> + Send;

	/// Hand `job` to the existing offline queue for a disconnected sidecar.
	fn enqueue_offline(&self, job: Job) -> usize;

	/// Whether `error` is a transient error where nothing was sent.
	fn is_retryable(&self, error: &Self::Error) -> bool;

	/// Observe a recorded gap entry (for logging); defaults to a no-op.
	fn note_gap(&self, _gap: &Gap) {}
}
