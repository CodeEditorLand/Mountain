//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Transition: Transition

use crate::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Phase::LifecyclePhasePhaseType as Phase;

/// The forward transition applied by the lifecycle actor.
///
/// Only produced when a command actually advanced the phase; a lower or equal
/// requested phase produces no `Transition`.
#[derive(Clone, Copy)]
pub struct Transition {
	/// Phase held immediately before the advance.
	pub Previous: Phase,

	/// Phase held after the advance.
	pub Current: Phase,
}
