//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingSnapshot: PendingSnapshot

/// Immutable snapshot of the pending DAP request ids and the next sequence.
///
/// Published by `PendingReactor` after every applied command. Senders never
/// leave the actor; the snapshot exposes only ids so readers can inspect the
/// pending set without touching a waiter.
#[derive(Clone, Debug)]
pub struct PendingSnapshot {
	/// Pending awaited DAP responses keyed by request `seq`.
	pub PendingDAPRequests: BBTreeSet<u64>,

	/// Next DAP request sequence that `NextSequence` will allocate.
	pub NextDAPSeq: u64,
}

use bbtree::unsync::BBTreeSet;
