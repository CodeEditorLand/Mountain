//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Proactor: bounded per-sidecar notification proactor
//!
//! ## Contract
//!
//! - `Proactor::new(transport, config)` MUST build a proactor with empty lanes,
//!   a gap ring bounded to `config.gap_capacity` and zeroed counters.
//! - `submit(job) -> Outcome<()>` MUST, inside a Tokio runtime, push the job
//!   into its sidecar's bounded FIFO lane, evicting the oldest job on overflow
//!   (counting `dropped` and recording a `Dropped` gap), mark the lane's worker
//!   active when none is, spawn exactly one worker for it through
//!   `Hosted::Execution::Spawn::Owned` (the worker is already bounded by its
//!   per-sidecar FIFO lane, so it takes no lane permit), and return
//!   `Outcome::Queued(())` without awaiting delivery. Outside a runtime it MUST
//!   return `Outcome::Degraded` without enqueueing and count `degraded`.
//! - `run_lane` MUST pop and process jobs in FIFO order until the lane is
//!   empty, then clear `worker_active` and remove the empty lane.
//! - `process` MUST hand a job for a disconnected sidecar to
//!   `Transport::enqueue_offline` (counting `queued_offline`), otherwise run
//!   `Hosted::Execution::BestEffort::Attempt::Attempt::run_with` under the configured
//!   bounded policy and `Transport::is_retryable`: success counts `delivered`,
//!   failure counts `failed` and records a bounded `Failed` gap with the
//!   attempts spent; both add `attempts - 1` to `retried`. It MUST NOT return
//!   early on failure in a way that stops the lane.
//! - `release_worker` MUST clear a stale `worker_active` mark when a worker
//!   unwinds and respawn a worker if jobs remain and a runtime is available.
//! - `metrics()` MUST return an owned `BestEffortMetrics` snapshot.
//!
//! ## Limits
//!
//! - Internal helper; production submits through `Submit::Fn` and reads
//!   `Diagnostics::Snapshot`.
//! - One worker per non-empty sidecar lane; a worker exits when its lane is
//!   empty and is spawned again on the next accepted job.
//! - Lock poisoning is tolerated by taking the inner state; the proactor itself
//!   never unwraps or panics.

/// A bounded per-sidecar fire-and-forget notification proactor.
pub struct Proactor<T: Transport> {
	/// The delivery port (Vine in production, an in-memory double in tests).
	transport: Arc<T>,

	/// Bounds and retry policy captured at construction.
	config: Configuration,

	/// Locked lanes, gap ring and counters.
	state: Mutex<State>,
}

impl<T: Transport> Proactor<T> {
	/// Build a proactor over `transport` with `config`.
	pub fn new(transport: Arc<T>, config: Configuration) -> Arc<Self> {
		Arc::new(Self {
			transport,
			config,
			state: Mutex::new(State::new(config)),
		})
	}

	/// Accept `job` into its sidecar's bounded FIFO lane and return at once.
	pub fn submit(self: &Arc<Self>, job: Job) -> Outcome<()> {
		if !Hosted::Execution::Runtime::Available() {
			let mut state = self.lock();

			state.degraded = state.degraded.saturating_add(1);

			return Outcome::degraded(
				(),
				"no Tokio runtime; notification not scheduled",
			);
		}

		let sidecar = job.sidecar.clone();

		let capacity = self.config.per_sidecar_capacity;

		let (spawn_worker, gap) = {
			let mut state = self.lock();

			state.submitted = state.submitted.saturating_add(1);

			let (evicted, spawn_worker) = {
				let lane = state
					.lanes
					.entry(sidecar.clone())
					.or_insert_with(|| Lane::new(capacity));

				let evicted = lane.queue.push(job);

				let spawn_worker = !lane.worker_active;

				if spawn_worker {
					lane.worker_active = true;
				}

				(evicted, spawn_worker)
			};

			(
				spawn_worker,
				match evicted {
					Some(evicted) => {
						state.dropped = state.dropped.saturating_add(1);

						Some(state.record_gap(
							GapKind::Dropped,
							&evicted.sidecar,
							&evicted.method,
							format!(
								"per-sidecar queue capacity {} exceeded; dropped \
							 oldest notification",
								capacity
							),
							0,
						))
					},

					None => None,
				},
			)
		};

		if let Some(gap) = gap {
			self.transport.note_gap(&gap);
		}

		if spawn_worker {
			self.spawn_worker(sidecar);
		}

		Outcome::queued(())
	}

	/// Take an owned diagnostic snapshot of counters and retained gaps.
	pub fn metrics(&self) -> BestEffortMetrics {
		let state = self.lock();

		BestEffortMetrics {
			submitted: Common::Notice::ContainerCount::New(state.submitted),

			delivered: Common::Notice::ContainerCount::New(state.delivered),

			queued_offline: Common::Notice::ContainerCount::New(
				state.queued_offline,
			),

			retried: Common::Notice::ContainerCount::New(state.retried),

			dropped: Common::Notice::ContainerCount::New(state.dropped),

			failed: Common::Notice::ContainerCount::New(state.failed),

			degraded: Common::Notice::ContainerCount::New(state.degraded),

			pending: Common::Notice::ContainerCount::New(state.pending() as u64),

			gaps_evicted: Common::Notice::ContainerCount::New(
				state.gaps.dropped() as u64,
			),

			last_gaps: state.gaps.iter().cloned().collect(),
		}
	}

	/// Lock the state, tolerating a poisoned mutex.
	fn lock(&self) -> MutexGuard<'_, State> {
		match self.state.lock() {
			Ok(guard) => guard,

			Err(poisoned) => poisoned.into_inner(),
		}
	}

	/// Spawn the single worker that drains `sidecar`'s lane.
	fn spawn_worker(self: &Arc<Self>, sidecar: String) {
		let proactor = Arc::clone(self);

		let _Joined = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let _guard =
					WorkerGuard::new(Arc::clone(&proactor), sidecar.clone());

				proactor.run_lane(sidecar).await;
			},
		);
	}

	/// Drain the sidecar's lane in FIFO order until it is empty.
	async fn run_lane(self: &Arc<Self>, sidecar: String) {
		while let Some(job) = self.pop_next(&sidecar) {
			self.process(job).await;
		}
	}

	/// Pop the oldest job for `sidecar`; on an empty lane release the worker
	/// mark and drop the empty lane.
	fn pop_next(&self, sidecar: &str) -> Option<Job> {
		let mut state = self.lock();

		let job = {
			let Some(lane) = state.lanes.get_mut(sidecar) else {
				return None;
			};

			let job = lane.queue.pop_front();

			if job.is_none() {
				lane.worker_active = false;
			}

			job
		};

		if job.is_none() {
			state.lanes.remove(sidecar);
		}

		job
	}

	/// Deliver one job or hand it to the offline queue.
	async fn process(&self, job: Job) {
		if !self.transport.is_connected(&job.sidecar) {
			// swallow-policy: justified: enqueue_offline returns the offline
			// queue depth; not a failure
			let _ = self.transport.enqueue_offline(job);

			let mut state = self.lock();

			state.queued_offline = state.queued_offline.saturating_add(1);

			return;
		}

		let transport = Arc::clone(&self.transport);

		let attempted = Attempt::run_with(
			self.config.policy,
			|error| transport.is_retryable(error),
			|_attempt| {
				let transport = Arc::clone(&transport);

				let job = job.clone();

				async move { transport.deliver(job).await }
			},
		)
		.await;

		let retried = attempted.retried();

		let attempts = attempted.attempts;

		match attempted.outcome {
			Outcome::Delivered { .. } => {
				let mut state = self.lock();

				state.delivered = state.delivered.saturating_add(1);

				state.retried =
					state.retried.saturating_add(u64::from(retried));
			},

			other => {
				let detail = other
					.detail()
					.unwrap_or("notification delivery failed")
					.to_string();

				let gap = {
					let mut state = self.lock();

					state.failed = state.failed.saturating_add(1);

					state.retried =
						state.retried.saturating_add(u64::from(retried));

					state.record_gap(
						GapKind::Failed,
						&job.sidecar,
						&job.method,
						detail,
						attempts,
					)
				};

				self.transport.note_gap(&gap);
			},
		}
	}

	/// Release a worker's ownership mark; respawn if jobs remain after an
	/// unexpected unwind.
	pub(super) fn release_worker(self: &Arc<Self>, sidecar: &str) {
		let respawn = {
			let mut state = self.lock();

			let (respawn, remove) = match state.lanes.get_mut(sidecar) {
				None => (false, false),

				Some(lane) => {
					if !lane.worker_active {
						(false, lane.queue.is_empty())
					} else {
						lane.worker_active = false;

						if lane.queue.is_empty() {
							(false, true)
						} else if Hosted::Execution::Runtime::Available() {
							lane.worker_active = true;

							(true, false)
						} else {
							(false, false)
						}
					}
				},
			};

			if remove {
				state.lanes.remove(sidecar);
			}

			respawn
		};

		if respawn {
			self.spawn_worker(sidecar.to_string());
		}
	}
}

use std::sync::{Arc, Mutex, MutexGuard};

use ::Hosted::Execution::BestEffort::{Attempt::Attempt, Outcome::Outcome};

use super::{
	BestEffortMetrics,
	Configuration,
	GapKind,
	Job,
	Lane::Lane,
	State::State,
	Transport,
	WorkerGuard::WorkerGuard,
};
