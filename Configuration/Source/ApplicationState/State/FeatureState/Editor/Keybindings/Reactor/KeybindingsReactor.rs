//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::KeybindingsReactor: KeybindingsReactor

/// Typed reactor that solely owns the keybinding aggregate.
///
/// The aggregate starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command computes its result against
/// the actor-owned aggregate, swaps in a new immutable `Arc<Snapshot>` and
/// publishes it to the shared `Latest` before replying.
pub struct KeybindingsReactor {
	/// The keybinding aggregate owned by this actor.
	State: Arc<Snapshot>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<Snapshot>>,
}

impl KeybindingsReactor {
	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(
		Initial: Arc<Snapshot>,

		Snapshot: Latest<Arc<Snapshot>>,
	) -> Self {
		Self { State: Initial, Snapshot }
	}

	/// Replaces the actor-owned aggregate with `Next` and publishes it to the
	/// shared latest-value cell.
	fn Publish(&mut self, Next: Snapshot) {
		let Published = Arc::new(Next);

		self.State = Arc::clone(&Published);

		self.Snapshot.publish(Published);
	}
}

impl Reactor for KeybindingsReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::AddKeybinding { command_id, keybinding, when, reply } => {
				let mut Next = (*self.State).clone();

				Next.Entries.retain(|Entry| Entry.CommandID != command_id);

				Next.Entries.push(KeybindingEntry {
					CommandID: command_id,
					Keybinding: keybinding,
					When: when,
					Source: None,
				});

				Next.Revision = Next.Revision.wrapping_add(1);

				self.Publish(Next);

				let _ = reply.send(());
			},

			Command::AddKeybindingFromSource {
				command_id,

				keybinding,

				when,

				source,

				reply,
			} => {
				let mut Next = (*self.State).clone();

				Next.Entries.retain(|Entry| {
					!(Entry.CommandID == command_id
						&& Entry.Source.as_deref() == Some(source.as_str()))
				});

				Next.Entries.push(KeybindingEntry {
					CommandID: command_id,
					Keybinding: keybinding,
					When: when,
					Source: Some(source),
				});

				Next.Revision = Next.Revision.wrapping_add(1);

				self.Publish(Next);

				let _ = reply.send(());
			},

			Command::RemoveKeybinding { command_id, reply } => {
				let mut Next = (*self.State).clone();

				let Before = Next.Entries.len();

				Next.Entries.retain(|Entry| Entry.CommandID != command_id);

				if Next.Entries.len() != Before {
					Next.Revision = Next.Revision.wrapping_add(1);
				}

				self.Publish(Next);

				let _ = reply.send(());
			},

			Command::RemoveKeybindingsBySource { source, reply } => {
				let mut Next = (*self.State).clone();

				let Before = Next.Entries.len();

				Next.Entries.retain(|Entry| {
					Entry.Source.as_deref() != Some(source.as_str())
				});

				let Removed = Before - Next.Entries.len();

				if Removed > 0 {
					Next.Revision = Next.Revision.wrapping_add(1);
				}

				self.Publish(Next);

				let _ = reply.send(Removed);
			},

			Command::SetResolvedCache { stamp, rules, reply } => {
				let mut Next = (*self.State).clone();

				Next.ResolvedCache = Some(ResolvedKeybindingCache {
					Stamp: stamp,
					Rules: rules,
				});

				self.Publish(Next);

				let _ = reply.send(());
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::{Command::Command, Snapshot::ReactorSnapshotRowType as Snapshot};
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::{
	KeybindingEntry::KeybindingsKeybindingEntry as KeybindingEntry,
	ResolvedKeybindingCache::KeybindingsResolvedKeybindingCache as ResolvedKeybindingCache,
};
