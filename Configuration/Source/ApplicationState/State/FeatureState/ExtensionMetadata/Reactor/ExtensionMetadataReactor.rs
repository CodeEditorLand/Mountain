//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::ExtensionMetadataReactor: ExtensionMetadataReactor

/// Typed reactor that solely owns the extension metadata map.
///
/// The map starts as a copy of the snapshot handed over at spawn time.
/// Afterwards this actor is the only writer: every command mutates the owned
/// map, publishes a new immutable snapshot through `Reactor::Latest`, then
/// replies so a writer that awaits the reply can immediately observe it.
pub struct ExtensionMetadataReactor {
	/// The metadata map owned by this actor, keyed by extension id.
	Metadata: SnapshotMap,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<SnapshotMap>>,
}

impl ExtensionMetadataReactor {
	/// Creates a reactor owning a copy of `Initial` and publishing snapshots
	/// to `Snapshot`.
	pub fn new(
		Initial: Arc<SnapshotMap>,

		Snapshot: Latest<Arc<SnapshotMap>>,
	) -> Self {
		let Metadata = BBTreeMap::new();

		let _ = Initial.scan::<String, ()>(.., |Key, Stored| {
			let _ = Metadata.insert(Key.clone(), Stored.clone());

			ControlFlow::Continue(())
		});

		Self { Metadata, Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned map.
	fn Publish(&self) {
		let Next = BBTreeMap::new();

		let _ = self.Metadata.scan::<String, ()>(.., |Key, Stored| {
			let _ = Next.insert(Key.clone(), Stored.clone());

			ControlFlow::Continue(())
		});

		self.Snapshot.publish(Arc::new(Next));
	}

	/// Number of entries in the owned map.
	fn Len(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.Metadata.scan::<String, ()>(.., |_, _| {
			Count += 1;

			ControlFlow::Continue(())
		});

		Count
	}

	/// Shallow-merges `Metadata` into the object stored for `ID`, or into a
	/// fresh object when the entry is missing or not an object.
	fn Merge(&mut self, ID: &str, Metadata: &Map<String, Value>) -> Value {
		let mut Merged = self
			.Metadata
			.read(ID, |_, Stored| Stored.clone())
			.unwrap_or_else(|| json!({}));

		match Merged {
			Value::Object(ref mut Fields) => {
				for (Key, Entry) in Metadata {
					Fields.insert(Key.clone(), Entry.clone());
				}
			},

			_ => {
				Merged = Value::Object(Metadata.clone());
			},
		}

		let _ = self.Metadata.insert(ID.to_string(), Merged.clone());

		Merged
	}
}

impl Reactor for ExtensionMetadataReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::Merge { id, metadata, reply } => {
				let Merged = self.Merge(&id, &metadata);

				self.Publish();

				let _ = reply.send(Merged);
			},

			Command::Get { id, reply } => {
				let Stored =
					self.Metadata.read(&id, |_, Stored| Stored.clone());

				let _ = reply.send(Stored);
			},

			Command::Remove { id, reply } => {
				let Removed = self.Metadata.remove(&id).is_some();

				self.Publish();

				let _ = reply.send(Removed);
			},

			Command::Clear { reply } => {
				// Mirrors the default `Clear`: collect every key, remove each
				// one, and count how many removals actually found an entry.
				let mut Keys: Vec<String> = Vec::new();

				let _ = self.Metadata.scan::<String, ()>(.., |Key, _| {
					Keys.push(Key.clone());

					ControlFlow::Continue(())
				});

				let mut Removed = 0usize;

				for Key in Keys {
					if self.Metadata.remove(&Key).is_some() {
						Removed += 1;
					}
				}

				self.Publish();

				let _ = reply.send(Removed);
			},

			Command::GetAll { reply } => {
				let All = BBTreeMap::new();

				let _ = self.Metadata.scan::<String, ()>(.., |Key, Stored| {
					let _ = All.insert(Key.clone(), Stored.clone());

					ControlFlow::Continue(())
				});

				let _ = reply.send(All);
			},

			Command::Len { reply } => {
				let _ = reply.send(self.Len());
			},

			Command::Contains { id, reply } => {
				let _ = reply.send(self.Metadata.contains_key(&id));
			},
		}
	}
}

use std::{ops::ControlFlow, sync::Arc};

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use bbtree::BBTreeMap;
use serde_json::{Map, Value, json};

use super::{
	Command::Command,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
};
