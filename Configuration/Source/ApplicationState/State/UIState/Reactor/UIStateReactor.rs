//! # LibraryMountain::ApplicationState::State::UIState::Reactor::UIStateReactor: UIStateReactor

/// Typed reactor that solely owns the pending UI request map.
///
/// Every oneshot sender lives inside this actor after an `Add`; readers only
/// ever see an immutable snapshot of the pending ids published through
/// `Latest`.
pub struct UIStateReactor {
	/// Pending request senders owned by this actor.
	Pending: BBTreeMap<
		String,
		oneshot::Sender<Result<Value, Error_Common::ErrorCommon>>,
	>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<BBTreeSet<String>>>,
}

impl UIStateReactor {
	/// Creates a reactor with an empty pending map publishing snapshots to
	/// `Snapshot`.
	pub fn new(Snapshot: Latest<Arc<BBTreeSet<String>>>) -> Self {
		Self { Pending: BBTreeMap::new(), Snapshot }
	}

	/// Publishes a new immutable snapshot of the pending request ids.
	fn Publish(&self) {
		let IDs: BBTreeSet<String> = self.Pending.keys().cloned().collect();

		self.Snapshot.publish(Arc::new(IDs));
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
			Command::Add { id, sender, reply } => {
				// Inserting over an existing id drops the replaced sender.
				self.Pending.insert(id, sender);

				self.Publish();

				let _ = reply.send(());
			},

			Command::Remove { id, reply } => {
				let Sender = self.Pending.remove(&id);

				self.Publish();

				let _ = reply.send(Sender);
			},

			Command::ClearAll { reply } => {
				// Clearing the map drops every pending sender.
				self.Pending.clear();

				self.Publish();

				let _ = reply.send(());
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;
use tokio::sync::oneshot;
use Common::Error::Common as Error_Common;

use super::Command::Command;
