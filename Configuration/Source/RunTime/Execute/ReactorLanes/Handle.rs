//! # LibraryMountain::RunTime::Execute::ReactorLanes::Handle: lane registry and direct spawn
//!
//! ## Contract
//!
//! - `New([Interactive, Normal, Background])` builds three independent
//!   semaphores with the given positive capacities, an empty in-flight
//!   `Reactor::RequestSlab` and zeroed counters.
//! - `Submit(Lane, Operation)` awaits one `OwnedSemaphorePermit` from that
//!   lane's semaphore, registers the admitted task in the `RequestSlab`, spawns
//!   `Operation` directly with `tokio::spawn` and returns its
//!   `JoinHandle<F::Output>`; the permit moves into the spawned task and is
//!   released when the task finishes, panics or is dropped.
//! - A settle guard removes the task's slab entry and increments exactly one of
//!   `Completed`, `Panicked` or `Dropped` when the task settles.
//! - Every spawned operation runs inside `InLane::Scope`, so nested code can
//!   observe `InLane::Fn()` and run inline instead of re-admitting.
//! - `Metrics()` reports the current `Snapshot`.
//!
//! ## Limits
//!
//! - `Submit` waits for admission in the caller's task; it never spawns a
//!   waiter. A caller dropped while waiting releases its `Waiting` count and
//!   spawns nothing.
//! - `Submit` does not box the future: the spawned task is monomorphised for
//!   `Operation`'s concrete type.
//! - `Submit` panics when called outside a Tokio runtime (`tokio::spawn`'s own
//!   contract).
//! - Dropping the returned `JoinHandle` detaches the task; it does not abort
//!   it. Aborting (or runtime shutdown) drops the future and counts as
//!   `Dropped`.

/// A shared registry of the three bounded execution lanes.
#[derive(Clone)]
pub struct Handle {

	State:Arc<State>,
}

struct State {

	Lanes:[LaneState; 3],

	InFlight:Mutex<Reactor::RequestSlab<Lane>>,
}

struct LaneState {

	Semaphore:Arc<Semaphore>,

	Capacity:usize,

	Waiting:AtomicU64,

	Submitted:AtomicU64,

	Completed:AtomicU64,

	Panicked:AtomicU64,

	Dropped:AtomicU64,
}

impl Handle {

	/// Builds a handle with explicit `[Interactive, Normal, Background]`
	/// capacities.
	///
	/// # Panics
	///
	/// Panics when any capacity is zero.
	pub fn New(Capacities:[usize; 3]) -> Self {
		assert!(
			Capacities.iter().all(|Each| *Each > 0),

			"ReactorLanes capacities must be positive"
		);

		let State = Arc::new(State {
			Lanes:std::array::from_fn(|Index| {
				LaneState {
					Semaphore:Arc::new(Semaphore::new(Capacities[Index])),

					Capacity:Capacities[Index],

					Waiting:AtomicU64::new(0),

					Submitted:AtomicU64::new(0),

					Completed:AtomicU64::new(0),

					Panicked:AtomicU64::new(0),

					Dropped:AtomicU64::new(0),
				}
			}),

			InFlight:Mutex::new(Reactor::RequestSlab::new()),
		});

		Self { State }
	}

	/// Returns the configured permit count of `Lane`.
	pub fn Capacity(&self, Lane:Lane) -> usize {
		self.State.Lanes[Lane.Index()].Capacity
	}

	/// Awaits admission on `Lane` and spawns `Operation` directly on Tokio.
	pub async fn Submit<F>(
		&self,

		Lane:Lane,

		Operation:F,
	) -> JoinHandle<F::Output>
	where
		F: Future + Send + 'static,

		F::Output: Send + 'static, {
		let State = Arc::clone(&self.State);

		let LaneState = &State.Lanes[Lane.Index()];

		LaneState.Waiting.fetch_add(1, Ordering::Relaxed);

		let Waiting = WaitingGuard(&LaneState.Waiting);

		let Semaphore = Arc::clone(&LaneState.Semaphore);

		let Permit = Semaphore
			.acquire_owned()
			.await
			.expect("ReactorLanes admission semaphore is never closed");

		drop(Waiting);

		let Key = State.InFlight.lock().insert(Lane);

		LaneState.Submitted.fetch_add(1, Ordering::Relaxed);

		let Guard =
			SettleGuard { State:Arc::clone(&State), Lane, Key, Finished:false };

		tokio::spawn(super::InLane::Scope(async move {
			let mut Guard = Guard;

			let Output = Operation.await;

			Guard.Finished = true;

			drop(Guard);

			drop(Permit);

			Output
		}))
	}

	/// Returns a snapshot of lane admission and settlement metrics.
	pub fn Metrics(&self) -> Metrics::Snapshot {
		let LaneSnapshot = |Index:usize| {
			let LaneState = &self.State.Lanes[Index];

			let Active = LaneState
				.Capacity
				.saturating_sub(LaneState.Semaphore.available_permits());

			Metrics::LaneSnapshot {
				Capacity:LaneState.Capacity,

				Active,

				Waiting:LaneState.Waiting.load(Ordering::Relaxed) as usize,

				Submitted:LaneState.Submitted.load(Ordering::Relaxed),

				Completed:LaneState.Completed.load(Ordering::Relaxed),

				Panicked:LaneState.Panicked.load(Ordering::Relaxed),

				Dropped:LaneState.Dropped.load(Ordering::Relaxed),
			}
		};

		Metrics::Snapshot {
			Interactive:LaneSnapshot(Lane::Interactive.Index()),

			Normal:LaneSnapshot(Lane::Normal.Index()),

			Background:LaneSnapshot(Lane::Background.Index()),

			Tracked:self.State.InFlight.lock().len(),
		}
	}
}

struct WaitingGuard<'a>(&'a AtomicU64);

impl Drop for WaitingGuard<'_> {

	fn drop(&mut self) { self.0.fetch_sub(1, Ordering::Relaxed); }
}

struct SettleGuard {

	State:Arc<State>,

	Lane:Lane,

	Key:Reactor::RequestKey,

	Finished:bool,
}

impl Drop for SettleGuard {

	fn drop(&mut self) {
		let LaneState = &self.State.Lanes[self.Lane.Index()];

		if self.Finished {
			LaneState.Completed.fetch_add(1, Ordering::Relaxed);
		} else if std::thread::panicking() {
			LaneState.Panicked.fetch_add(1, Ordering::Relaxed);
		} else {
			LaneState.Dropped.fetch_add(1, Ordering::Relaxed);
		}

		let _Removed = self.State.InFlight.lock().remove(self.Key);
	}
}

use std::{
	future::Future,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use parking_lot::Mutex;

use tokio::{sync::Semaphore, task::JoinHandle};

use super::{Lane::Enum as Lane, Metrics};
