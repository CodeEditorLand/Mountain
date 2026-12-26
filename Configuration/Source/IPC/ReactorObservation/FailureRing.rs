//! # LibraryMountain::IPC::ReactorObservation::FailureRing: bounded recent failures
//!
//! ## Contract
//!
//! - `FailureRing::new(capacity)` retains at most `capacity` recent failures
//!   oldest-first in a `Reactor::Ring`; pushing at capacity evicts the oldest
//!   and increments `dropped`.
//! - `entries()` returns a snapshot oldest-first; `clear()` drops retained
//!   entries while `dropped` stays cumulative.
//! - All methods are safe across threads and recover a poisoned lock.
//!
//! ## Limits
//!
//! - Fixed capacity at construction; memory never grows with unique failures.
//! - Stores metadata only (command, static reason, error length).

use std::sync::{Mutex, MutexGuard};

use Reactor::Ring;

use super::Failure::Failure;

/// Maximum failures retained by the process-wide failure ring.
pub const CAPACITY:usize = 64;

/// A bounded, thread-safe ring of recent native failures.
#[derive(Debug)]
pub struct FailureRing {

	/// Guarded bounded ring, oldest first.
	inner:Mutex<Ring<Failure>>,
}

impl FailureRing {

	/// Build an empty failure ring bounded to `capacity` records.
	pub fn new(capacity:usize) -> Self {
		Self { inner:Mutex::new(Ring::new(capacity)) }
	}

	/// Lock the ring, recovering a poisoned guard.
	fn lock(&self) -> MutexGuard<'_, Ring<Failure>> {
		self.inner.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
	}

	/// Fixed maximum number of retained failure records.
	pub fn capacity(&self) -> usize { self.lock().capacity() }

	/// Number of retained failure records.
	pub fn len(&self) -> usize { self.lock().len() }

	/// Whether no failure is retained.
	pub fn is_empty(&self) -> bool { self.lock().is_empty() }

	/// Cumulative failures evicted or refused because the ring was full.
	pub fn dropped(&self) -> u64 { self.lock().dropped() }

	/// Append one failure, evicting the oldest record when full.
	pub fn push(&self, failure:Failure) {
		let mut ring = self.lock();

		let _ = ring.push(failure);
	}

	/// Snapshot retained failures oldest-first.
	pub fn entries(&self) -> Vec<Failure> {
		self.lock().iter().cloned().collect()
	}

	/// Drop retained failures; `dropped` stays cumulative.
	pub fn clear(&self) { self.lock().clear(); }
}
