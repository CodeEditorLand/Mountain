//! # LibraryMountain::ApplicationState::State::ConfigurationState::Reactor::ConfigurationReactor: ConfigurationReactor

/// Typed reactor that solely owns one configuration scope's tree.
///
/// The tree starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every `Replace` swaps in a new `Arc<Value>` and
/// publishes it to the shared `Latest` before replying, so readers observe
/// immutable snapshots and never block on a mutex.
pub struct ConfigurationReactor {
	/// The scope tree owned by this actor.
	Tree: Arc<Value>,

	/// Latest-value cell shared with the scope handle's snapshot readers.
	Snapshot: Latest<Arc<Value>>,
}

impl ConfigurationReactor {
	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(Initial: Arc<Value>, Snapshot: Latest<Arc<Value>>) -> Self {
		Self { Tree: Initial, Snapshot }
	}
}

impl Reactor for ConfigurationReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::Replace { value, reply } => {
				self.Tree = Arc::new(value);

				// Publish the immutable snapshot before acknowledging so a
				// writer that awaits the reply can immediately observe it.
				self.Snapshot.publish(Arc::clone(&self.Tree));

				let _ = reply.send(());
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use serde_json::Value;

use super::Command::Command;
