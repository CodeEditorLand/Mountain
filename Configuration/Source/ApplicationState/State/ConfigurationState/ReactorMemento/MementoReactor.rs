//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReactorMemento::MementoReactor: MementoReactor

/// Typed reactor that solely owns one memento scope's map.
///
/// The map starts as a copy of the snapshot handed over at spawn time.
/// Afterwards this actor is the only writer: every mutation updates the owned
/// map, publishes a fresh immutable `Arc<SnapshotMap>` to the shared `Latest`,
/// and then replies, so readers observe immutable snapshots and never block on
/// a mutex.
pub struct MementoReactor {
	/// The scope map owned by this actor.
	Map: SnapshotMap,

	/// Latest-value cell shared with the scope handle's snapshot readers.
	Snapshot: Latest<Arc<SnapshotMap>>,
}

impl MementoReactor {
	/// Creates a reactor owning a copy of `Initial` and publishing snapshots
	/// to `Snapshot`.
	pub fn new(
		Initial: Arc<SnapshotMap>,

		Snapshot: Latest<Arc<SnapshotMap>>,
	) -> Self {
		let mut Map: SnapshotMap = SnapshotMap::new();

		let _ = Initial.scan::<String, ()>(.., |Key, Stored| {
			let _ = Map.insert(Key.clone(), Stored.clone());

			ControlFlow::Continue(())
		});

		Self { Map, Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned map.
	fn Publish(&self) {
		let Next: SnapshotMap = SnapshotMap::new();

		let _ = self.Map.scan::<String, ()>(.., |Key, Stored| {
			let _ = Next.insert(Key.clone(), Stored.clone());

			ControlFlow::Continue(())
		});

		self.Snapshot.publish(Arc::new(Next));
	}
}

impl Reactor for MementoReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::GetValue { key, reply } => {
				let _ = reply.send(
					self.Map.read(key.as_str(), |_, Value| Value.clone()),
				);
			},

			Command::GetAll { reply } => {
				let _ = reply.send({
					let Eliminated: BBTreeMap<String, Value> =
						self.Map.range_cloned::<String, _>(..).collect();

					Eliminated
				});
			},

			Command::SetValue { key, value, reply } => {
				let Old =
					self.Map.read(key.as_str(), |_, Stored| Stored.clone());

				let _ = self.Map.insert(key, value);

				self.Publish();

				let _ = reply.send(Old);
			},

			Command::ClearValue { key, reply } => {
				let Old =
					self.Map.read(key.as_str(), |_, Stored| Stored.clone());

				let _ = self.Map.remove(key.as_str());

				self.Publish();

				let _ = reply.send(Old);
			},

			Command::ReplaceAll { storage, reply } => {
				let Old: BBTreeMap<String, Value> =
					self.Map.range_cloned::<String, _>(..).collect();

				let mut Next: SnapshotMap = SnapshotMap::new();

				for (Key, Value) in storage {
					let _ = Next.insert(Key, Value);
				}

				self.Map = Next;

				self.Publish();

				let _ = reply.send(Old);
			},

			Command::ClearAll { reply } => {
				let Old: BBTreeMap<String, Value> =
					self.Map.range_cloned::<String, _>(..).collect();

				self.Map = SnapshotMap::new();

				self.Publish();

				let _ = reply.send(Old);
			},
		}
	}
}

use std::{ops::ControlFlow, sync::Arc};

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use super::{
	Command::Command,
	Snapshot::ReactorMementoSnapshotType as SnapshotMap,
};
