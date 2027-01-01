//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Snapshot: Snapshot

use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Phase::LifecyclePhasePhaseType as Phase,
	Lifecycle::Starting,
};

/// Immutable snapshot of the lifecycle aggregate.
///
/// The actor replaces the whole snapshot on every forward transition; readers
/// borrow the latest published `Arc<Snapshot>` and read the phase number.
#[derive(Clone, Copy)]
pub struct Snapshot {

	/// Current lifecycle phase.
	pub Phase:Phase,
}

impl Snapshot {

	/// Creates a snapshot holding `Phase`.
	pub fn new(Phase:Phase) -> Self { Self { Phase } }
}

impl Default for Snapshot {

	/// A snapshot at the initial `Starting` phase.
	fn default() -> Self { Self::new(Starting) }
}
