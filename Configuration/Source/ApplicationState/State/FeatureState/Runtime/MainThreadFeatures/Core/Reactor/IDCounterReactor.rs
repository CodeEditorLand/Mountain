//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::IDCounterReactor: IDCounterReactor

/// Typed reactor that solely owns one monotonic `u64` counter.
///
/// The counter starts at the value supplied at spawn time. Every `Next`
/// command returns the value held before the increment, wraps on overflow like
/// the default `AtomicU64::fetch_add`, publishes the new value as an immutable
/// snapshot, then replies.
pub struct IDCounterReactor {
	/// Current counter value owned by this actor.
	Value: u64,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<u64>>,
}

impl IDCounterReactor {
	/// Creates a reactor starting at `*Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(Initial: Arc<u64>, Snapshot: Latest<Arc<u64>>) -> Self {
		Self { Value: *Initial, Snapshot }
	}

	/// Publishes the new counter value.
	fn Publish(&self) { self.Snapshot.publish(Arc::new(self.Value)); }
}

impl Reactor for IDCounterReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::Next { reply } => {
				let Current = self.Value;

				self.Value = self.Value.wrapping_add(1);

				self.Publish();

				let _ = reply.send(Current);
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::IDCounterCommand::Command;
