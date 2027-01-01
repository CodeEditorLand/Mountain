//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Config: bounds, deadlines and retry policy
//!
//! ## Contract
//!
//! - `Config::default()` is the legacy-compatible opt-in baseline: a small
//!   bounded prepare pool, a bounded FIFO queue, one total prepare deadline and
//!   no outer retries (gallery transport already retries bounded inside
//!   `Gallery::Transport::Send_With_Retry`).
//! - `Sanitized()` clamps every capacity to at least one so the runtime can
//!   never be built with a zero permit pool, zero mailbox, zero ledger or zero
//!   waiter bound. `max_queue` is the only bound that may legitimately be zero
//!   (refuse new flights as soon as the prepare pool is full).
//! - `From_Env()` reads positive integer overrides
//!   (`LAND_EXTENSION_INSTALL_MAX_IN_FLIGHT`, `..._MAX_QUEUE`,
//!   `..._MAX_WAITERS`, `..._COMMIT_CAPACITY`, `..._TIMEOUT_MS`); invalid or
//!   zero values are ignored and the default is kept.
//!
//! ## Limits
//!
//! - Environment overrides are read once, when the process-wide `Runtime` is
//!   first built; later environment changes do not resize a live proactor.
//! - `timeout` bounds only the prepare/download stage. A commit that has
//!   started is non-cancellable and has no deadline, because the blocking VSIX
//!   swap cannot be pre-empted safely.

use std::time::Duration;

/// Bounds, deadlines and retry policy for one extension install/download
/// proactor runtime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
	/// Maximum concurrent prepare/download operations admitted to
	/// `Reactor::Operation::Operations`.
	pub max_in_flight: usize,

	/// Maximum flights waiting for a prepare permit in the bounded FIFO queue.
	pub max_queue: usize,

	/// Maximum waiters (callers) attached to one single-flight entry. A
	/// duplicate caller beyond this bound is refused with
	/// `InstallGap::WaiterLimit`.
	pub max_waiters: usize,

	/// Maximum concurrent non-cancellable commit operations.
	pub commit_capacity: usize,

	/// One total deadline for a prepare/download operation, including its
	/// outer retries and backoff.
	pub timeout: Duration,

	/// Maximum attempts for one prepare/download operation; zero is treated as
	/// one by the operation runtime. Commit attempts are never retried.
	pub max_attempts: u32,

	/// Fixed backoff between retryable prepare attempts.
	pub backoff: Duration,

	/// Capacity of the bounded settlement ledger ring.
	pub ledger_capacity: usize,

	/// Capacity of the bounded completion mailbox and of the completion
	/// broadcast channel.
	pub completion_capacity: usize,
}

impl Default for Configuration {
	fn default() -> Self {
		Self {
			max_in_flight: 2,

			max_queue: 16,

			max_waiters: 32,

			commit_capacity: 2,

			// Large downloads (for example rust-analyzer) must fit; this is a
			// total deadline, not an idle timeout.
			timeout: Duration::from_secs(300),

			max_attempts: 1,

			backoff: Duration::ZERO,

			ledger_capacity: 256,

			completion_capacity: 256,
		}
	}
}

impl Configuration {
	/// Return a copy with a different prepare/download in-flight bound.
	pub fn With_Max_In_Flight(mut self, max_in_flight: usize) -> Self {
		self.max_in_flight = max_in_flight.max(1);

		self
	}

	/// Return a copy with a different bounded queue length (zero refuses new
	/// flights once the prepare pool is full).
	pub fn With_Max_Queue(mut self, max_queue: usize) -> Self {
		self.max_queue = max_queue;

		self
	}

	/// Return a copy with a different per-flight waiter bound.
	pub fn With_Max_Waiters(mut self, max_waiters: usize) -> Self {
		self.max_waiters = max_waiters.max(1);

		self
	}

	/// Return a copy with a different commit in-flight bound.
	pub fn With_Commit_Capacity(mut self, commit_capacity: usize) -> Self {
		self.commit_capacity = commit_capacity.max(1);

		self
	}

	/// Return a copy with a different total prepare deadline.
	pub fn With_Timeout(mut self, timeout: Duration) -> Self {
		self.timeout = timeout;

		self
	}

	/// Return a copy with a bounded outer prepare attempt policy.
	pub fn With_Attempts(
		mut self,

		max_attempts: u32,

		backoff: Duration,
	) -> Self {
		self.max_attempts = max_attempts;

		self.backoff = backoff;

		self
	}

	/// Clamp every capacity that must be non-zero.
	pub fn Sanitized(mut self) -> Self {
		self.max_in_flight = self.max_in_flight.max(1);

		self.max_waiters = self.max_waiters.max(1);

		self.commit_capacity = self.commit_capacity.max(1);

		self.ledger_capacity = self.ledger_capacity.max(1);

		self.completion_capacity = self.completion_capacity.max(1);

		self
	}

	/// Build a configuration from the documented positive-integer environment
	/// overrides, falling back to `Configuration::default()` for every absent
	/// or invalid value.
	pub fn From_Env() -> Self {
		let mut config = Self::default();

		if let Some(value) =
			Env_Positive("LAND_EXTENSION_INSTALL_MAX_IN_FLIGHT")
		{
			config.max_in_flight = value;
		}

		if let Some(value) = Env_Positive("LAND_EXTENSION_INSTALL_MAX_QUEUE") {
			config.max_queue = value;
		}

		if let Some(value) = Env_Positive("LAND_EXTENSION_INSTALL_MAX_WAITERS")
		{
			config.max_waiters = value;
		}

		if let Some(value) =
			Env_Positive("LAND_EXTENSION_INSTALL_COMMIT_CAPACITY")
		{
			config.commit_capacity = value;
		}

		if let Some(value) = Env_Positive("LAND_EXTENSION_INSTALL_TIMEOUT_MS") {
			config.timeout = Duration::from_millis(value as u64);
		}

		config.Sanitized()
	}
}

/// Read one positive `usize` environment variable; absent, non-numeric and
/// zero values are ignored.
fn Env_Positive(name: &str) -> Option<usize> {
	Hosted::Environment::Read::String(name)
		.and_then(|value| value.trim().parse::<usize>().ok())
		.filter(|value| *value > 0)
}
