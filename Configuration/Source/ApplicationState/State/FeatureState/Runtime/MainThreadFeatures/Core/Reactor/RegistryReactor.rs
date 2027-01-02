//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::RegistryReactor: RegistryReactor

/// Typed reactor that solely owns one MainThread JSON registry.
///
/// The registry starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command mutates the owned map with the
/// same semantics as the default `Core::Registry::CoreRegistryRowType`,
/// publishes a new immutable snapshot through `Reactor::Latest`, then replies
/// so a writer that awaits the reply can immediately observe it.
pub struct RegistryReactor {
	/// Registry entries owned by this actor, keyed by string identifier.
	Entries: SnapshotMap,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<SnapshotMap>>,
}

impl RegistryReactor {
	/// Creates a reactor owning the entries of `Initial` and publishing
	/// snapshots to `Snapshot`.
	pub fn new(
		Initial: Arc<SnapshotMap>,

		Snapshot: Latest<Arc<SnapshotMap>>,
	) -> Self {
		Self { Entries: (*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned map.
	fn Publish(&self) { self.Snapshot.publish(Arc::new(self.Entries.clone())); }
}

impl Reactor for RegistryReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::Insert { key, value, reply } => {
				let Replaced = self
					.Entries
					.insert(key, Arc::new(value))
					.map(|Entry| (*Entry).clone());

				self.Publish();

				let _ = reply.send(Replaced);
			},

			Command::Remove { key, reply } => {
				let Removed =
					self.Entries.remove(&key).map(|Entry| (*Entry).clone());

				self.Publish();

				let _ = reply.send(Removed);
			},

			Command::Take { key, reply } => {
				let Taken =
					self.Entries.remove(&key).map(|Entry| (*Entry).clone());

				self.Publish();

				let _ = reply.send(Taken);
			},

			Command::Update { key, change, reply } => {
				let Applied = match self.Entries.get_mut(&key) {
					Some(Entry) => {
						change(Arc::make_mut(Entry));

						true
					},

					None => false,
				};

				if Applied {
					self.Publish();
				}

				let _ = reply.send(Applied);
			},

			Command::UpdateEntry { key, change, reply } => {
				let Applied = match self.Entries.get_mut(&key) {
					Some(Entry) => {
						let Value_ = Arc::make_mut(Entry);

						if !Value_.is_object() {
							*Value_ = json!({});
						}

						match Value_.as_object_mut() {
							Some(Object) => {
								change(Object);

								true
							},

							None => false,
						}
					},

					None => false,
				};

				if Applied {
					self.Publish();
				}

				let _ = reply.send(Applied);
			},

			Command::Merge { key, patch, reply } => {
				let Result = match self.Entries.get_mut(&key) {
					Some(Existing) => {
						let Stored = Arc::make_mut(Existing);

						if Stored.is_object() && patch.is_object() {
							if let (Some(Target), Some(Source)) =
								(Stored.as_object_mut(), patch.as_object())
							{
								for (Name, Value_) in Source {
									Target.insert(Name.clone(), Value_.clone());
								}
							}
						} else {
							*Stored = patch.clone();
						}

						Some(Stored.clone())
					},

					None => {
						self.Entries.insert(key, Arc::new(patch.clone()));

						Some(patch)
					},
				};

				self.Publish();

				let _ = reply.send(Result);
			},

			Command::Append { key, item, reply } => {
				let Stored = Arc::make_mut(
					self.Entries
						.entry(key)
						.or_insert_with(|| Arc::new(Value::Array(Vec::new()))),
				);

				if !Stored.is_array() {
					*Stored = Value::Array(Vec::new());
				}

				if let Some(Array) = Stored.as_array_mut() {
					Array.push(item);
				}

				self.Publish();

				let _ = reply.send(());
			},

			Command::AppendField { key, field, item, reply } => {
				let Stored = Arc::make_mut(
					self.Entries
						.entry(key)
						.or_insert_with(|| Arc::new(json!({}))),
				);

				if !Stored.is_object() {
					*Stored = json!({});
				}

				if let Some(Object) = Stored.as_object_mut() {
					let Slot = Object
						.entry(field)
						.or_insert_with(|| Value::Array(Vec::new()));

					if !Slot.is_array() {
						*Slot = Value::Array(Vec::new());
					}

					if let Some(Array) = Slot.as_array_mut() {
						Array.push(item);
					}
				}

				self.Publish();

				let _ = reply.send(());
			},

			Command::SetField { key, field, value, reply } => {
				let Applied = match self.Entries.get_mut(&key) {
					Some(Entry) => {
						let Stored = Arc::make_mut(Entry);

						if !Stored.is_object() {
							*Stored = json!({});
						}

						match Stored.as_object_mut() {
							Some(Object) => {
								Object.insert(field, value);

								true
							},

							None => false,
						}
					},

					None => false,
				};

				if Applied {
					self.Publish();
				}

				let _ = reply.send(Applied);
			},

			Command::Increment { key, reply } => {
				let Stored = Arc::make_mut(
					self.Entries
						.entry(key)
						.or_insert_with(|| Arc::new(json!(0))),
				);

				let Current = Stored.as_u64().unwrap_or(0).saturating_add(1);

				*Stored = json!(Current);

				self.Publish();

				let _ = reply.send(Current);
			},

			Command::Clear { reply } => {
				self.Entries.clear();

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
use serde_json::{Value, json};

use super::{
	Command::Command,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
};
