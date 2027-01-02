//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Support: in-memory transport double
//!
//! ## Contract
//!
//! - `FakeTransport` MUST record delivered and offline jobs separately, count
//!   every `deliver` call, and pop scripted failures in FIFO order before
//!   succeeding.
//! - `FakeError::Transient` MUST be classified retryable and
//!   `FakeError::Permanent` MUST not.
//! - `wait_until` MUST yield to the current-thread runtime until a condition
//!   holds or fail the test after a fixed number of yields.
//!
//! ## Limits
//!
//! - Test support only; no network, no timing and no Tokio runtime of its own.

/// A scripted transport error for tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FakeError {
	/// A transient error where nothing was sent; retryable.
	Transient(&'static str),

	/// A permanent error; not retryable.
	Permanent(&'static str),
}

impl FakeError {
	/// Whether this error is retryable.
	pub fn is_retryable(&self) -> bool { matches!(self, Self::Transient(_)) }
}

impl std::fmt::Display for FakeError {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Transient(message) | Self::Permanent(message) => {
				formatter.write_str(message)
			},
		}
	}
}

/// An in-memory `Transport` double with scripted failures.
pub struct FakeTransport {
	/// Whether `is_connected` reports true.
	connected: AtomicBool,

	/// Scripted failures popped before a delivery succeeds.
	pub failures: Mutex<VecDeque<FakeError>>,

	/// Successfully delivered jobs in delivery order.
	pub delivered: Mutex<Vec<Job>>,

	/// Jobs handed to the offline queue in enqueue order.
	pub offline: Mutex<Vec<Job>>,

	/// Number of `deliver` calls, including failed attempts.
	pub calls: AtomicU64,
}

impl FakeTransport {
	/// Build a connected double with no scripted failures.
	pub fn new() -> Self {
		Self {
			connected: AtomicBool::new(true),

			failures: Mutex::new(VecDeque::new()),

			delivered: Mutex::new(Vec::new()),

			offline: Mutex::new(Vec::new()),

			calls: AtomicU64::new(0),
		}
	}

	/// Whether the double currently reports connected.
	pub fn connected(&self) -> bool { self.connected.load(Ordering::SeqCst) }

	/// Set whether the double reports connected.
	pub fn set_connected(&self, connected: bool) {
		self.connected.store(connected, Ordering::SeqCst);
	}

	/// Append scripted failures consumed by the next `deliver` calls.
	pub fn fail_next(&self, errors: impl IntoIterator<Item = FakeError>) {
		self.failures.lock().unwrap().extend(errors);
	}

	/// The methods of successfully delivered jobs, in delivery order.
	pub fn delivered_methods(&self) -> Vec<String> {
		self.delivered
			.lock()
			.unwrap()
			.iter()
			.map(|job| job.method.clone())
			.collect()
	}

	/// The methods handed to the offline queue, in enqueue order.
	pub fn offline_methods(&self) -> Vec<String> {
		self.offline
			.lock()
			.unwrap()
			.iter()
			.map(|job| job.method.clone())
			.collect()
	}

	/// Number of successfully delivered jobs.
	pub fn delivered_count(&self) -> usize {
		self.delivered.lock().unwrap().len()
	}

	/// Number of jobs handed to the offline queue.
	pub fn offline_count(&self) -> usize { self.offline.lock().unwrap().len() }

	/// Number of `deliver` calls, including failed attempts.
	pub fn calls(&self) -> u64 { self.calls.load(Ordering::SeqCst) }
}

impl Transport for FakeTransport {
	type Error = FakeError;

	fn is_connected(&self, _sidecar: &str) -> bool { self.connected() }

	async fn deliver(&self, job: Job) -> Result<(), Self::Error> {
		self.calls.fetch_add(1, Ordering::SeqCst);

		let failure = self.failures.lock().unwrap().pop_front();

		match failure {
			Some(error) => Err(error),

			None => {
				self.delivered.lock().unwrap().push(job);

				Ok(())
			},
		}
	}

	fn enqueue_offline(&self, job: Job) -> usize {
		let mut offline = self.offline.lock().unwrap();

		offline.push(job);

		offline.len()
	}

	fn is_retryable(&self, error: &Self::Error) -> bool { error.is_retryable() }
}

/// Build a notification job for tests.
pub fn job(sidecar: &str, method: &str) -> Job {
	Job::new(sidecar, method, json!({ "method": method }))
}

/// Build a test config with zero retry backoff.
pub fn config(
	capacity: usize,

	gap_capacity: usize,

	max_attempts: u32,
) -> Configuration {
	Configuration::new(capacity, gap_capacity, RetryPolicy::new(max_attempts))
}

/// Build a proactor over a shared fake transport.
pub fn proactor(
	transport: &Arc<FakeTransport>,

	config: Configuration,
) -> Arc<Proactor<FakeTransport>> {
	Proactor::new(Arc::clone(transport), config)
}

/// Yield to the current-thread runtime until `condition` holds.
pub async fn wait_until(mut condition: impl FnMut() -> bool) {
	for _ in 0..100_000 {
		if condition() {
			return;
		}

		tokio::task::yield_now().await;
	}

	panic!("condition was not reached within 100000 yields");
}

use std::{
	collections::VecDeque,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
};

use ::Hosted::Execution::BestEffort::RetryPolicy::RetryPolicy;
use serde_json::json;

use super::super::{Configuration, Job, Proactor, Transport};
