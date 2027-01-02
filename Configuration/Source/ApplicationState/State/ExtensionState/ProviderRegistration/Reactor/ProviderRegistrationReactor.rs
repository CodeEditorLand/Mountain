//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::ProviderRegistrationReactor: ProviderRegistrationReactor

/// Typed reactor that solely owns the language provider table.
///
/// The table starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned table, publishes
/// a new immutable snapshot through `Reactor::Latest`, then replies so a writer
/// that awaits the reply can immediately observe it.
pub struct ProviderRegistrationReactor {
	/// The provider table owned by this actor, keyed by handle.
	Providers: SnapshotMap,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<SnapshotMap>>,
}

impl ProviderRegistrationReactor {
	/// Creates a reactor owning the providers of `Initial` and publishing
	/// snapshots to `Snapshot`.
	pub fn new(
		Initial: Arc<SnapshotMap>,

		Snapshot: Latest<Arc<SnapshotMap>>,
	) -> Self {
		Self { Providers: (*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned table.
	fn Publish(&self) {
		self.Snapshot.publish(Arc::new(self.Providers.clone()));
	}
}

impl Reactor for ProviderRegistrationReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::RegisterProvider { handle, provider, reply } => {
				let _ = self
					.Providers
					.insert(u64::from(handle), Arc::new(provider));

				self.Publish();

				let _ = reply.send(());
			},

			Command::UnregisterProvider { handle, reply } => {
				let Existed =
					self.Providers.remove(&u64::from(handle)).is_some();

				self.Publish();

				let _ = reply.send(Existed);
			},

			Command::Clear { reply } => {
				let Removed = self.Providers.len();

				self.Providers.clear();

				self.Publish();

				let _ = reply.send(Removed);
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::{
	Command::Command,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
};
