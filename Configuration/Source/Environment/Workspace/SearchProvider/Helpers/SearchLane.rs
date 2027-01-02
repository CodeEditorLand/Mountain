//! # LibraryMountain::Environment::Workspace::SearchProvider::Helpers::SearchLane: bounded admission lane for concurrent searches
//!
//! ## Contract
//!
//! - `SearchLane::Global()` returns the process-wide admission lane backed by
//!   one `tokio::sync::Semaphore` with `MAX_CONCURRENT_SEARCHES` permits.
//! - `Acquire(<CancelFlag>)` waits for one owned permit before the walk is
//!   spawned on the blocking pool and returns `None` when the cooperative
//!   `Hosted::Time::Scope::Scope` cancellation handle is cancelled while waiting
//!   (woken directly by the scope, no poll interval). The permit is held for
//!   the whole search (walk plus final progress flush) so at most
//!   `MAX_CONCURRENT_SEARCHES` text searches walk and stream at once.
//!
//! ## Limits
//!
//! - Waiting searches queue fairly through Tokio's semaphore; a search whose
//!   `timeout_ms` deadline passes while queued still starts once admitted and
//!   then quits at the first walker callback, because the deadline is created
//!   per walker thread as before.
//! - The lane is process-wide rather than per `MountainEnvironment`; only
//!   compiled with `ReactorSearch`.

/// Maximum number of text searches allowed to walk concurrently.
pub(crate) const MAX_CONCURRENT_SEARCHES: usize = 3;

/// Bounded admission lane for concurrent text searches.
pub(crate) struct SearchLane {
	/// Process-wide permit pool.
	Permits: Arc<Semaphore>,
}

impl SearchLane {
	/// Create a lane with `MAX_CONCURRENT_SEARCHES` permits.
	fn New() -> Self {
		Self { Permits: Arc::new(Semaphore::new(MAX_CONCURRENT_SEARCHES)) }
	}

	/// Return the process-wide search lane.
	pub(crate) fn Global() -> &'static Self {
		static LANE: OnceLock<SearchLane> = OnceLock::new();

		LANE.get_or_init(Self::New)
	}

	/// Wait for one search permit. Returns `None` when the cooperative
	/// cancellation flag is already set or flips before a permit is granted.
	pub(crate) async fn Acquire(
		&self,

		CancelFlag: Option<Hosted::Time::Scope::Scope>,
	) -> Option<OwnedSemaphorePermit> {
		let Acquire = self.Permits.clone().acquire_owned();

		tokio::pin!(Acquire);

		let Some(Flag) = CancelFlag else {
			return Acquire.await.ok();
		};

		loop {
			if Flag.Is_Cancelled() {
				return None;
			}

			tokio::select! {
				Result = &mut Acquire => {
					let Permit = Result.ok()?;

					if Flag.Is_Cancelled() {
						return None;
					}

					return Some(Permit);
				},

				() = Flag.Cancelled() => return None,
			}
		}
	}
}

use std::sync::{Arc, OnceLock};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};
