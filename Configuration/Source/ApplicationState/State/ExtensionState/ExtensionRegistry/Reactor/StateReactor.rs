//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::StateReactor: StateReactor

use std::{path::PathBuf, sync::Arc};

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::{RegistrySnapshot::RegistrySnapshot, StateCommand::StateCommand};

/// Typed reactor that solely owns scan paths, enabled proposed APIs and the
/// provider-handle counter.
///
/// After start this actor is the only writer of those state areas: every
/// command updates the owned state, publishes a new immutable
/// `Arc<RegistrySnapshot>` to the shared `Latest` and then replies, so a
/// writer that awaits the reply can immediately observe the change and readers
/// never block on a mutex.
pub struct StateReactor {
	/// Paths owned by this actor.
	ExtensionScanPaths: Vec<PathBuf>,

	/// Enabled proposed APIs owned by this actor.
	EnabledProposedAPIs: BBTreeMap<String, Vec<String>>,

	/// Next provider-handle value owned by this actor.
	NextProviderHandle: u32,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<RegistrySnapshot>>,
}

impl StateReactor {
	/// Creates a reactor seeded from `Initial` and publishing snapshots to
	/// `Snapshot`.
	///
	/// The provider-handle counter starts at 1, matching the default registry.
	pub fn new(
		Initial: Arc<RegistrySnapshot>,

		Snapshot: Latest<Arc<RegistrySnapshot>>,
	) -> Self {
		Self {
			ExtensionScanPaths: Initial.ExtensionScanPaths.clone(),

			EnabledProposedAPIs: Initial.EnabledProposedAPIs.clone(),

			NextProviderHandle: 1,

			Snapshot,
		}
	}

	/// Publishes a new immutable snapshot of the actor-owned read state.
	fn Publish(&self) {
		self.Snapshot.publish(Arc::new(RegistrySnapshot {
			ExtensionScanPaths: self.ExtensionScanPaths.clone(),

			EnabledProposedAPIs: self.EnabledProposedAPIs.clone(),
		}));
	}
}

impl Reactor for StateReactor {
	type Command = StateCommand;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			StateCommand::SetExtensionScanPaths { paths, reply } => {
				self.ExtensionScanPaths = paths;

				self.Publish();

				let _ = reply.send(());
			},

			StateCommand::AddExtensionScanPath { path, reply } => {
				self.ExtensionScanPaths.push(path);

				self.Publish();

				let _ = reply.send(());
			},

			StateCommand::EnableProposedAPI {
				extension_id,

				api_name,

				reply,
			} => {
				self.EnabledProposedAPIs
					.entry(extension_id)
					.or_default()
					.push(api_name);

				self.Publish();

				let _ = reply.send(());
			},

			StateCommand::SetEnabledProposedAPIs { apis, reply } => {
				self.EnabledProposedAPIs = apis;

				self.Publish();

				let _ = reply.send(());
			},

			StateCommand::NextProviderHandle { reply } => {
				let current = self.NextProviderHandle;

				// `wrapping_add` matches the default atomic counter's wrap at
				// `u32::MAX`.
				self.NextProviderHandle = current.wrapping_add(1);

				let _ = reply.send(current);
			},

			StateCommand::ResetProviderHandle { reply } => {
				self.NextProviderHandle = 1;

				let _ = reply.send(());
			},
		}
	}
}

use bbtree::unsync::BBTreeMap;