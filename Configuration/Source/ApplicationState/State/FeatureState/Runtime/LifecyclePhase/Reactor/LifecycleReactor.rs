//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::LifecycleReactor: LifecycleReactor

/// Typed reactor that solely owns the current lifecycle phase.
///
/// The aggregate starts at the phase handed over at spawn time. Afterwards
/// this actor is the only writer: every forward command replaces the immutable
/// `Arc<Snapshot>`, publishes it to the shared `Latest`, wakes `PhaseNotify`
/// waiters and only then replies. Lower or equal phases are ignored and never
/// publish, notify or reply with a transition.
pub struct LifecycleReactor {
	/// Current phase owned by this actor.
	State: Phase,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Shared notify handle woken on every actual forward transition.
	Notify: Arc<Notify>,
}

impl LifecycleReactor {
	/// Creates a reactor seeded from `Initial`, publishing snapshots to
	/// `Snapshot` and waking `Notify` on every actual forward transition.
	pub fn new(
		Initial: Arc<Snapshot>,

		Snapshot: Latest<Arc<Snapshot>>,

		Notify: Arc<Notify>,
	) -> Self {
		Self { State: Initial.Phase, Snapshot, Notify }
	}

	/// Applies the monotonic guard: advances only when `NewPhase` is greater
	/// than the actor-owned phase. On advance it logs, publishes a new
	/// immutable snapshot, wakes `PhaseNotify` waiters and returns the applied
	/// transition; otherwise it returns `None`.
	fn Advance(&mut self, NewPhase: Phase) -> Option<Transition> {
		if NewPhase <= self.State {
			return None;
		}

		let Previous = self.State;

		dev_log!(
			"lifecycle",
			"[LifecyclePhaseState] Phase advanced: {} → {}",
			Previous,
			NewPhase
		);

		self.State = NewPhase;

		self.Snapshot.publish(Arc::new(Snapshot::new(NewPhase)));

		// Wake all `LifecycleWhenPhase` waiters after the snapshot is visible.
		self.Notify.notify_waiters();

		Some(Transition { Previous, Current: NewPhase })
	}
}

impl Reactor for LifecycleReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::SetPhase { new_phase, reply } => {
				let _ = self.Advance(new_phase);

				let _ = reply.send(());
			},

			Command::Advance { new_phase, reply } => {
				let _ = reply.send(self.Advance(new_phase));
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use tokio::sync::Notify;

use super::{Command::Command, Snapshot::Snapshot, Transition::Transition};
use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Phase::LifecyclePhasePhaseType as Phase,
	dev_log,
};
