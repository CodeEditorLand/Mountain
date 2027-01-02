//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::UIState::UIStateReactor: UIStateReactor

/// Typed reactor that solely owns the UI-state aggregate.
///
/// The aggregate starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every `UpdateUIState` swaps in a new
/// immutable `Arc<UIStateSynchronization>` and publishes it to the shared
/// `Latest` before replying.
pub struct UIStateReactor {
	/// The UI-state aggregate owned by this actor.
	State: Arc<UIStateSynchronization>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<UIStateSynchronization>>,
}

impl UIStateReactor {
	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(
		Initial: Arc<UIStateSynchronization>,

		Snapshot: Latest<Arc<UIStateSynchronization>>,
	) -> Self {
		Self { State: Initial, Snapshot }
	}

	/// Replaces the actor-owned aggregate with `Next` and publishes it to the
	/// shared latest-value cell.
	fn Publish(&mut self, Next: UIStateSynchronization) {
		let Published = Arc::new(Next);

		self.State = Arc::clone(&Published);

		self.Snapshot.publish(Published);
	}
}

impl Reactor for UIStateReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::UpdateUIState { state, reply } => {
				self.Publish(state);

				let _ = reply.send(());
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::Command::Command;
use crate::IPC::WindAdvancedSync::UI::UIStateSynchronization::UIUIStateSynchronization as UIStateSynchronization;
