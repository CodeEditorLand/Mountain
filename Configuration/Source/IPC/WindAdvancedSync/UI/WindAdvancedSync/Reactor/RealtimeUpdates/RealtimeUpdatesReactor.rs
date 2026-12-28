//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::RealtimeUpdates::RealtimeUpdatesReactor: RealtimeUpdatesReactor

use std::{
	sync::Arc,
	time::{SystemTime, UNIX_EPOCH},
};

use ::Reactor::{
	Actor::{Outbox, Reactor},
	Latest,
};

use super::Command::Command;

use crate::IPC::WindAdvancedSync::UI::RealTimeUpdateManager::Struct as RealTimeUpdateManager;

/// Typed reactor that solely owns the real-time updates manager aggregate.
///
/// The aggregate starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command computes against the
/// actor-owned aggregate, swaps in a new immutable
/// `Arc<RealTimeUpdateManager>` and publishes it to the shared `Latest` before
/// replying.
pub struct RealtimeUpdatesReactor {

	/// The real-time updates aggregate owned by this actor.
	State:Arc<RealTimeUpdateManager>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot:Latest<Arc<RealTimeUpdateManager>>,
}

impl RealtimeUpdatesReactor {

	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(
		Initial:Arc<RealTimeUpdateManager>,

		Snapshot:Latest<Arc<RealTimeUpdateManager>>,
	) -> Self {
		Self { State:Initial, Snapshot }
	}

	/// Replaces the actor-owned aggregate with `Next` and publishes it to the
	/// shared latest-value cell.
	fn Publish(&mut self, Next:RealTimeUpdateManager) {
		let Published = Arc::new(Next);

		self.State = Arc::clone(&Published);

		self.Snapshot.publish(Published);
	}
}

impl Reactor for RealtimeUpdatesReactor {

	type Command = Command;

	type Event = ();

	fn handle(&mut self, command:Self::Command, _out:&mut Outbox<Self::Event>) {
		match command {
			Command::SubscribeToUpdates { target, subscriber, reply } => {
				let mut Next = (*self.State).clone();

				Next.Subscribers
					.entry(target)
					.or_insert_with(Vec::new)
					.push(subscriber);

				self.Publish(Next);

				let _ = reply.send(());
			},

			Command::QueueUpdate { update, reply } => {
				let mut Next = (*self.State).clone();

				Next.UpdateQueue.push(update);

				Next.LastBroadcast = SystemTime::now()
					.duration_since(UNIX_EPOCH)
					.unwrap_or_default()
					.as_secs();

				self.Publish(Next);

				let _ = reply.send(());
			},

			Command::TakePendingUpdates { reply } => {
				let mut Next = (*self.State).clone();

				let Pending = Next.UpdateQueue.clone();

				Next.UpdateQueue.clear();

				self.Publish(Next);

				let _ = reply.send(Pending);
			},
		}
	}
}
