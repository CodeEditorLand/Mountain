//! # LibraryMountain::ApplicationState::State::FeatureState::State::SearchReactor::Snapshot: immutable search snapshot
//!
//! ## Contract
//!
//! - Holds the active task abort handles keyed by search id, the cooperative
//!   cancellation flags keyed by search id and the next search-ID counter.
//! - Cloning the snapshot clones the ordered maps and shares the `Arc` flag
//!   values with the synchronous walkers.

/// Immutable in-flight search auxiliary snapshot.
#[derive(Clone)]
pub struct Snapshot {
	/// Active text-search task abort handles, keyed by search id.
	pub ActiveSearches: BBTreeMap<u64, AbortHandle>,

	/// Cooperative cancellation scopes, keyed by search id.
	pub SearchCancellationFlags: BBTreeMap<u64, Cancellation>,

	/// Next search identifier to mint (starts at 1).
	pub SearchIDCounter: u64,
}

use tokio::task::AbortHandle;
use Hosted::Time::Scope::Scope as Cancellation;
use bbtree::unsync::BBTreeMap;
