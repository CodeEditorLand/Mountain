//! # LibraryMountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Snapshot: immutable cancellation snapshot
//!
//! ## Contract
//!
//! - Holds the pending cancellation senders keyed by renderer request id.
//! - Cloning the snapshot clones the map of `Clone`-able watch senders; a
//!   published snapshot is never mutated afterwards.

/// Immutable language-provider cancellation snapshot.
#[derive(Clone)]
pub struct Snapshot {

	/// Pending cancellation senders keyed by renderer request id.
	pub Cancellations:BBTreeMap<String, watch::Sender<bool>>,
}


use tokio::sync::watch;

use bbtree::unsync::BBTreeMap;
