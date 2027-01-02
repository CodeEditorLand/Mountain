//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Command: Command

/// Typed commands accepted by the lifecycle reactor.
pub enum Command {
	/// Advances the phase when `new_phase` is greater than the actor-owned
	/// current phase and replies after the new snapshot is published and
	/// `PhaseNotify` waiters are woken.
	SetPhase {
		/// Requested new phase; lower or equal phases are ignored.
		new_phase: Phase,

		/// Completes after the forward transition has been published and
		/// waiters woken (or immediately when ignored).
		reply: oneshot::Sender<()>,
	},

	/// Advances the phase when `new_phase` is greater than the actor-owned
	/// current phase and replies with the applied transition, or `None` when
	/// the requested phase did not move forward.
	Advance {
		/// Requested new phase; lower or equal phases are ignored.
		new_phase: Phase,

		/// Completes with the applied transition after the new snapshot has
		/// been published and waiters woken, or `None` when ignored.
		reply: oneshot::Sender<Option<Transition>>,
	},
}

use tokio::sync::oneshot;

use super::Transition::Transition;

use crate::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Phase::LifecyclePhasePhaseType as Phase;
