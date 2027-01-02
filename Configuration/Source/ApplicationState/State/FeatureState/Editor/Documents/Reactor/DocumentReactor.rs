//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::DocumentReactor: DocumentReactor

/// Typed reactor that solely owns the open-document map.
///
/// The map starts as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned map, builds a
/// new immutable `Arc<BBTreeMap<String, DocumentStateDTO>>` snapshot and
/// publishes it to the shared `Latest` before replying, so readers observe
/// immutable snapshots and never block on a mutex.
pub struct DocumentReactor {
	/// The open-document map owned by this actor.
	Documents: BBTreeMap<String, DocumentStateDTO>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<BBTreeMap<String, DocumentStateDTO>>>,
}

impl DocumentReactor {
	/// Creates a reactor owning a copy of `Initial` and publishing snapshots
	/// to `Snapshot`.
	pub fn new(
		Initial: Arc<BBTreeMap<String, DocumentStateDTO>>,

		Snapshot: Latest<Arc<BBTreeMap<String, DocumentStateDTO>>>,
	) -> Self {
		let Documents = BBTreeMap::new();

		let _ = Initial.scan::<String, ()>(.., |URI, Document| {
			let _ = Documents.insert(URI.clone(), Document.clone());

			ControlFlow::Continue(())
		});

		Self { Documents, Snapshot }
	}

	/// Builds a fresh immutable map from the actor-owned entries and
	/// publishes it to snapshot readers.
	fn Publish(&self) {
		let Next = BBTreeMap::new();

		let _ = self.Documents.scan::<String, ()>(.., |URI, Document| {
			let _ = Next.insert(URI.clone(), Document.clone());

			ControlFlow::Continue(())
		});

		self.Snapshot.publish(Arc::new(Next));
	}
}

impl Reactor for DocumentReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::AddOrUpdate { uri, document, reply } => {
				let _ = self.Documents.insert(uri, document);

				// Publish the immutable snapshot before acknowledging so a
				// writer that awaits the reply can immediately observe it.
				self.Publish();

				let _ = reply.send(());
			},

			Command::Remove { uri, reply } => {
				let Removed = self.Documents.remove(&uri);

				self.Publish();

				let _ = reply.send(Removed);
			},

			Command::Clear { reply } => {
				self.Documents = BBTreeMap::new();

				self.Publish();

				let _ = reply.send(());
			},
		}
	}
}

use std::{ops::ControlFlow, sync::Arc};

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use bbtree::BBTreeMap;

use super::Command::Command;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO;
