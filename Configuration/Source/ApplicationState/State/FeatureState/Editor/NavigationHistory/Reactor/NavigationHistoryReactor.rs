//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::NavigationHistoryReactor: NavigationHistoryReactor

/// Typed reactor that solely owns the navigation-history aggregate.
///
/// The aggregate starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command computes its result against
/// the actor-owned aggregate, swaps in a new immutable `Arc<Snapshot>` and
/// publishes it to the shared `Latest` before replying.
pub struct NavigationHistoryReactor {
	/// The navigation-history aggregate owned by this actor.
	State: Arc<Snapshot>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<Snapshot>>,
}

impl NavigationHistoryReactor {
	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(
		Initial: Arc<Snapshot>,

		Snapshot: Latest<Arc<Snapshot>>,
	) -> Self {
		Self { State: Initial, Snapshot }
	}

	/// Replaces the actor-owned aggregate with `Next` and publishes it to the
	/// shared latest-value cell.
	fn Publish(&mut self, Next: Snapshot) {
		let Published = Arc::new(Next);

		self.State = Arc::clone(&Published);

		self.Snapshot.publish(Published);
	}
}

impl Reactor for NavigationHistoryReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::Push { uri, reply } => {
				let mut Next = (*self.State).clone();

				// Truncate forward history.
				let NewIndex = Next.Index + 1;

				Next.Stack.truncate(NewIndex);

				Next.Stack.push(uri.clone());

				Next.Index = Next.Stack.len() - 1;

				let Index = Next.Index;

				self.Publish(Next);

				dev_log!(
					"history",
					"[NavigationHistoryState] Push uri={} index={}",
					uri,
					Index
				);

				let _ = reply.send(());
			},

			Command::GoBack { reply } => {
				if self.State.Stack.is_empty() || self.State.Index == 0 {
					let _ = reply.send(None);
				} else {
					let mut Next = (*self.State).clone();

					Next.Index -= 1;

					let Index = Next.Index;

					let URI = Next.Stack.get(Index).cloned();

					self.Publish(Next);

					dev_log!(
						"history",
						"[NavigationHistoryState] GoBack → index={} uri={:?}",
						Index,
						URI
					);

					let _ = reply.send(URI);
				}
			},

			Command::GoForward { reply } => {
				if self.State.Stack.is_empty()
					|| self.State.Index + 1 >= self.State.Stack.len()
				{
					let _ = reply.send(None);
				} else {
					let mut Next = (*self.State).clone();

					Next.Index += 1;

					let Index = Next.Index;

					let URI = Next.Stack.get(Index).cloned();

					self.Publish(Next);

					dev_log!(
						"history",
						"[NavigationHistoryState] GoForward → index={} \
						 uri={:?}",
						Index,
						URI
					);

					let _ = reply.send(URI);
				}
			},

			Command::Clear { reply } => {
				let mut Next = (*self.State).clone();

				Next.Stack.clear();

				Next.Index = 0;

				self.Publish(Next);

				dev_log!("history", "[NavigationHistoryState] Stack cleared");

				let _ = reply.send(());
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::{Command::Command, Snapshot::ReactorSnapshotRowType as Snapshot};
use crate::dev_log;
