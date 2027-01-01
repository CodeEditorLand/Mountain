//! # LibraryMountain::RunTime::Execute::ReactorLanes::Handle: lane registry adapter
//!
//! ## Contract
//!
//! - `New([Interactive, Normal, Background])` builds one
//!   `Hosted::Execution::Handle::Handle` with the given positive capacities;
//!   the semaphores, in-flight gauge and counters belong to that owner.
//! - `Submit` awaits lane admission and returns the directly spawned task's
//!   `JoinHandle<F::Output>`; `Try_Submit` refuses with `Overloaded` when the
//!   lane is full; `Submit_Blocking`/`Try_Submit_Blocking` run on Tokio's
//!   blocking pool; `Detached` refuses-or-spawns a `()` task; `Owned` spawns
//!   without a lane permit on the current runtime.
//! - `Capacity` reports the configured permit count and `Metrics` reports the
//!   owner's snapshot.
//!
//! ## Limits
//!
//! - This adapter holds no semaphore or counter of its own; every behavior and
//!   limit is the Hosted owner's documented behavior.
//! - `Submit` waits for admission in the caller's task; a dropped caller spawns
//!   nothing.

/// A shared registry of the three bounded execution lanes.
#[derive(Clone)]
pub struct Handle {
	Inner: Hosted::Execution::Handle::Handle,
}

impl Handle {
	/// Builds a handle with explicit `[Interactive, Normal, Background]`
	/// capacities.
	///
	/// # Panics
	///
	/// Panics when any capacity is zero.
	pub fn New(Capacities: [usize; 3]) -> Self {
		Self { Inner: Hosted::Execution::Handle::Handle::New(Capacities) }
	}

	/// Wraps an existing shared owner handle (used for the process-wide one).
	pub(super) fn From_Inner(Inner: Hosted::Execution::Handle::Handle) -> Self {
		Self { Inner }
	}

	/// Returns the configured permit count of `Lane`.
	pub fn Capacity(&self, Lane: Lane) -> usize {
		self.Inner.Capacity(Lane.Class())
	}

	/// Awaits admission on `Lane` and spawns `Operation` directly on Tokio.
	pub async fn Submit<F>(
		&self,

		Lane: Lane,

		Operation: F,
	) -> JoinHandle<F::Output>
	where
		F: Future + Send + 'static,
		F::Output: Send + 'static, {
		self.Inner.Submit(Lane.Class(), Operation).await
	}

	/// Refuses immediately with `Overloaded` when `Lane` has no free permit.
	pub fn Try_Submit<F>(
		&self,

		Lane: Lane,

		Operation: F,
	) -> Result<JoinHandle<F::Output>, Overloaded>
	where
		F: Future + Send + 'static,
		F::Output: Send + 'static, {
		self.Inner.Try_Submit(Lane.Class(), Operation)
	}

	/// Awaits admission on `Lane` and runs `Work` on Tokio's blocking pool.
	pub async fn Submit_Blocking<F, T>(
		&self,

		Lane: Lane,

		Work: F,
	) -> JoinHandle<T>
	where
		F: FnOnce() -> T + Send + 'static,
		T: Send + 'static, {
		self.Inner.Submit_Blocking(Lane.Class(), Work).await
	}

	/// Refuses immediately with `Overloaded` when `Lane` has no free permit.
	pub fn Try_Submit_Blocking<F, T>(
		&self,

		Lane: Lane,

		Work: F,
	) -> Result<JoinHandle<T>, Overloaded>
	where
		F: FnOnce() -> T + Send + 'static,
		T: Send + 'static, {
		self.Inner.Try_Submit_Blocking(Lane.Class(), Work)
	}

	/// Refuses-or-spawns an async task whose output is discarded.
	pub fn Detached<F>(
		&self,

		Lane: Lane,

		Operation: F,
	) -> Result<(), Overloaded>
	where
		F: Future<Output = ()> + Send + 'static, {
		self.Inner.Detached(Lane.Class(), Operation)
	}

	/// Spawns on the current runtime without a lane permit.
	pub fn Owned<F>(
		&self,

		Lane: Lane,

		Operation: F,
	) -> Option<JoinHandle<F::Output>>
	where
		F: Future + Send + 'static,
		F::Output: Send + 'static, {
		self.Inner.Owned(Lane.Class(), Operation)
	}

	/// Returns a snapshot of lane admission and settlement metrics.
	pub fn Metrics(&self) -> Hosted::Execution::Metrics::Snapshot {
		self.Inner.Metrics()
	}
}

use std::future::Future;

use tokio::task::JoinHandle;
pub use Hosted::Execution::Handle::{Overloaded, Unavailable};

use super::Lane::ReactorLanesLaneEnum as Lane;
