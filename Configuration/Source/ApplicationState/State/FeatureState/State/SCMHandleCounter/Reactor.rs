//! # LibraryMountain::ApplicationState::State::FeatureState::State::SCMHandleCounter::Reactor: SCMHandleCounterReactor

use std::sync::Arc;

use ::Reactor::{
	Actor::{Outbox, Reactor},
	Latest,
};

use super::{Command::Command, Snapshot::Snapshot};

/// Typed reactor that solely owns the source-control provider handle counter.
///
/// The counter starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command increments the owned counter,
/// publishes a new immutable `Arc<Snapshot>` through `Reactor::Latest`, then
/// replies with the pre-increment value.
pub struct SCMHandleCounterReactor {
	/// The counter state owned by this actor.
	State:Snapshot,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot:Latest<Arc<Snapshot>>,
}

impl SCMHandleCounterReactor {
	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(Initial:Arc<Snapshot>, Snapshot:Latest<Arc<Snapshot>>) -> Self {
		Self { State:(*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned state.
	fn Publish(&self) { self.Snapshot.publish(Arc::new(self.State.clone())); }
}

impl Reactor for SCMHandleCounterReactor {
	type Command = Command;

	type Event = ();

	fn handle(&mut self, command:Self::Command, _out:&mut Outbox<Self::Event>) {
		match command {
			Command::NextHandle { reply } => {
				let Handle = self.State.SCMHandleCounter;

				self.State.SCMHandleCounter = Handle.wrapping_add(1);

				self.Publish();

				let _ = reply.send(Handle);
			},
		}
	}
}
