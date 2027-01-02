//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::OutputChannelsReactor: OutputChannelsReactor

/// Typed reactor that solely owns the output channel table.
///
/// The table starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned table, publishes
/// a new immutable snapshot through `Reactor::Latest`, then replies so a
/// writer that awaits the reply can immediately observe it.
pub struct OutputChannelsReactor {
	/// The channel table owned by this actor.
	Channels: SnapshotMap,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<SnapshotMap>>,
}

impl OutputChannelsReactor {
	/// Creates a reactor owning the rows of `Initial` and publishing snapshots
	/// to `Snapshot`.
	pub fn new(
		Initial: Arc<SnapshotMap>,

		Snapshot: Latest<Arc<SnapshotMap>>,
	) -> Self {
		Self { Channels: (*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned table.
	fn Publish(&self) {
		self.Snapshot.publish(Arc::new(self.Channels.clone()));
	}

	/// Appends `Value` to `Buffer`, trimming the head when the buffer would
	/// exceed 10 MB. Keeps 1 MB of headroom below the cap after the new value
	/// fits, and trims on a UTF-8 character boundary.
	fn AppendWithinCap(Buffer: &mut String, Value: &str) {
		const MaxBufferSize: usize = 10 * 1_048_576;

		if Buffer.len() + Value.len() > MaxBufferSize {
			let mut TrimSize: usize = Buffer.len().saturating_sub({
				let Eliminated: usize = MaxBufferSize
					.saturating_sub(Value.len())
					.saturating_sub(1_048_576);

				Eliminated
			});

			while TrimSize > 0 && !Buffer.is_char_boundary(TrimSize) {
				TrimSize -= 1;
			}

			if TrimSize > 0 {
				let _ = Buffer.drain(..TrimSize);
			}
		}

		Buffer.push_str(Value);
	}
}

impl Reactor for OutputChannelsReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::AddOrUpdate { id, channel, reply } => {
				let _ = self.Channels.insert(id, Arc::new(channel));

				self.Publish();

				let _ = reply.send(());
			},

			Command::AddIfAbsent { id, channel, reply } => {
				let Inserted = match self.Channels.contains_key(&id) {
					true => false,

					false => {
						let _ = self.Channels.insert(id, Arc::new(channel));

						true
					},
				};

				self.Publish();

				let _ = reply.send(Inserted);
			},

			Command::Remove { id, reply } => {
				let _ = self.Channels.remove(&id);

				self.Publish();

				let _ = reply.send(());
			},

			Command::Clear { reply } => {
				self.Channels.clear();

				self.Publish();

				let _ = reply.send(());
			},

			Command::Register { id, name, reply } => {
				let State =
					Arc::make_mut(self.Channels.entry(id).or_insert_with(
						|| Arc::new(OutputChannelStateDTO::default()),
					));

				if State.Name.is_empty() {
					State.Name = name;
				}

				self.Publish();

				let _ = reply.send(());
			},

			Command::RecordAppend { id, text, reply } => {
				let State =
					Arc::make_mut(self.Channels.entry(id).or_insert_with(
						|| Arc::new(OutputChannelStateDTO::default()),
					));

				let _ = State.Append(&text);

				self.Publish();

				let _ = reply.send(());
			},

			Command::AppendContent { id, value, reply } => {
				let Applied = match self.Channels.get_mut(&id) {
					Some(Entry) => {
						Self::AppendWithinCap(
							&mut Arc::make_mut(Entry).Buffer,
							&value,
						);

						Some(())
					},

					None => None,
				};

				if Applied.is_some() {
					self.Publish();
				}

				let _ = reply.send(Applied);
			},

			Command::ReplaceContent { id, value, reply } => {
				let Applied = match self.Channels.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).Buffer = value;

						Some(())
					},

					None => None,
				};

				if Applied.is_some() {
					self.Publish();
				}

				let _ = reply.send(Applied);
			},

			Command::ClearContent { id, reply } => {
				let Applied = match self.Channels.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).Buffer.clear();

						Some(())
					},

					None => None,
				};

				if Applied.is_some() {
					self.Publish();
				}

				let _ = reply.send(Applied);
			},

			Command::SetVisibility { id, visible, reply } => {
				let Applied = match self.Channels.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).IsVisible = visible;

						Some(())
					},

					None => None,
				};

				if Applied.is_some() {
					self.Publish();
				}

				let _ = reply.send(Applied);
			},

			Command::Reveal { id, reply } => {
				// One visible output channel at a time: hide every other row
				// before marking this one visible so Close/Dispose report the
				// real owner.
				for (Identifier, Entry) in self.Channels.iter_mut() {
					if Identifier != &id && Entry.IsVisible {
						Arc::make_mut(Entry).IsVisible = false;
					}
				}

				let Found = match self.Channels.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).IsVisible = true;

						true
					},

					None => false,
				};

				self.Publish();

				let _ = reply.send(Found.then_some(()));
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
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO;
