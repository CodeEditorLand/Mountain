//! # LibraryMountain::ApplicationState::State::FeatureState::State::SCMHandleCounter::Snapshot: immutable counter snapshot
//!
//! ## Contract
//!
//! - Holds the next source-control provider handle counter.

/// Immutable source-control provider handle counter snapshot.
#[derive(Clone)]
pub struct Snapshot {
	/// Counter for generating unique SCM provider handles (starts at 1).
	pub SCMHandleCounter:u32,
}
