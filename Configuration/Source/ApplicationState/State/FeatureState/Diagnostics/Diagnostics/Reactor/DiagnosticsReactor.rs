//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::DiagnosticsReactor: DiagnosticsReactor

/// Typed reactor that solely owns the diagnostics map.
///
/// The map starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned map, publishes a
/// new immutable snapshot through `Reactor::Latest`, then replies so a writer
/// that awaits the reply can immediately observe it.
pub struct DiagnosticsReactor {
	/// The owner -> resource -> markers map owned by this actor.
	Map: SnapshotMap,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<SnapshotMap>>,
}

impl DiagnosticsReactor {
	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(
		Initial: Arc<SnapshotMap>,

		Snapshot: Latest<Arc<SnapshotMap>>,
	) -> Self {
		Self { Map: (*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned map.
	fn Publish(&self) { self.Snapshot.publish(Arc::new(self.Map.clone())); }
}

impl Reactor for DiagnosticsReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::SetByOwner { owner, diagnostics, reply } => {
				self.Map.insert(
					owner,
					Arc::new({
						let Eliminated: BBTreeMap<
							String,
							Arc<Vec<MarkerDataDTO>>,
						> = diagnostics
							.into_iter()
							.map(|(Resource, Markers)| {
								(Resource, Arc::new(Markers))
							})
							.collect();

						Eliminated
					}),
				);

				self.Publish();

				let _ = reply.send(());
			},

			Command::SetByOwnerAndResource {
				owner,

				resource,

				markers,

				reply,
			} => {
				Arc::make_mut(
					self.Map
						.entry(owner)
						.or_insert_with(|| Arc::new(BBTreeMap::new())),
				)
				.insert(resource, Arc::new(markers));

				self.Publish();

				let _ = reply.send(());
			},

			Command::ClearByOwner { owner, reply } => {
				let Removed = self
					.Map
					.remove(&owner)
					.map(|Resources| Resources.keys().cloned().collect());

				self.Publish();

				let _ = reply.send(Removed);
			},

			Command::ClearByOwnerAndResource { owner, resource, reply } => {
				let Removed = match self.Map.get_mut(&owner) {
					Some(Resources) => {
						Arc::make_mut(Resources).remove(&resource).is_some()
					},

					None => false,
				};

				self.Publish();

				let _ = reply.send(Removed);
			},

			Command::ClearAll { reply } => {
				self.Map.clear();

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
use bbtree::unsync::BBTreeMap;
use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use super::{
	Command::Command,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
};
