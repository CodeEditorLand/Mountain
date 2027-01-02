//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::WebviewsReactor: WebviewsReactor

/// Typed reactor that solely owns the four webview tables.
///
/// The tables start as the snapshot handed over at spawn time. Afterwards this
/// actor is the only writer: every command mutates the owned tables, publishes
/// a new immutable snapshot through `Reactor::Latest`, then replies so a
/// writer that awaits the reply can immediately observe it.
pub struct WebviewsReactor {
	/// The webview tables owned by this actor.
	Tables: Snapshot,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<Snapshot>>,
}

impl WebviewsReactor {
	/// Creates a reactor owning the tables of `Initial` and publishing
	/// snapshots to `Snapshot`.
	pub fn new(
		Initial: Arc<Snapshot>,

		Snapshot: Latest<Arc<Snapshot>>,
	) -> Self {
		Self { Tables: (*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned tables.
	fn Publish(&self) { self.Snapshot.publish(Arc::new(self.Tables.clone())); }
}

impl Reactor for WebviewsReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::AddOrUpdate { id, webview, reply } => {
				let _ =
					self.Tables.ActiveWebviews.insert(id, Arc::new(webview));

				self.Publish();

				let _ = reply.send(());
			},

			Command::Remove { id, reply } => {
				let _ = self.Tables.ActiveWebviews.remove(&id);

				self.Publish();

				let _ = reply.send(());
			},

			Command::Clear { reply } => {
				self.Tables.ActiveWebviews.clear();

				self.Publish();

				let _ = reply.send(());
			},

			Command::MarkReady { id, reply } => {
				let Found = match self.Tables.ActiveWebviews.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).MarkReady();

						true
					},

					None => false,
				};

				if Found {
					self.Publish();
				}

				let _ = reply.send(Found);
			},

			Command::SetHTML { id, html, reply } => {
				let Found = match self.Tables.ActiveWebviews.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).UpdateHTML(html);

						true
					},

					None => false,
				};

				if Found {
					self.Publish();
				}

				let _ = reply.send(Found);
			},

			Command::SetTitle { id, title, reply } => {
				let Applied = match self.Tables.ActiveWebviews.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).Title = title;

						true
					},

					None => false,
				};

				if Applied {
					self.Publish();
				}

				let _ = reply.send(());
			},

			Command::SetVisible { id, visible, reply } => {
				let Applied = match self.Tables.ActiveWebviews.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).IsVisible = visible;

						true
					},

					None => false,
				};

				if Applied {
					self.Publish();
				}

				let _ = reply.send(());
			},

			Command::RegisterViewProvider { view_id, registration, reply } => {
				let _ = self
					.Tables
					.ViewProviders
					.insert(view_id, Arc::new(registration));

				self.Publish();

				let _ = reply.send(());
			},

			Command::UnregisterViewProvider { view_id, reply } => {
				let Removed = self
					.Tables
					.ViewProviders
					.remove(&view_id)
					.map(|Registration| (*Registration).clone());

				if Removed.is_some() {
					self.Publish();
				}

				let _ = reply.send(Removed);
			},

			Command::RegisterSerializer { view_type, registration, reply } => {
				let _ = self
					.Tables
					.Serializers
					.insert(view_type, Arc::new(registration));

				self.Publish();

				let _ = reply.send(());
			},

			Command::UnregisterSerializer { view_type, reply } => {
				let Removed = self
					.Tables
					.Serializers
					.remove(&view_type)
					.map(|Registration| (*Registration).clone());

				if Removed.is_some() {
					self.Publish();
				}

				let _ = reply.send(Removed);
			},

			Command::SetRuntime { id, runtime, reply } => {
				let _ = self.Tables.Runtime.insert(id, Arc::new(runtime));

				self.Publish();

				let _ = reply.send(());
			},

			Command::RemoveRuntime { id, reply } => {
				let Removed = self
					.Tables
					.Runtime
					.remove(&id)
					.map(|Runtime| (*Runtime).clone());

				if Removed.is_some() {
					self.Publish();
				}

				let _ = reply.send(Removed);
			},

			Command::UpdateRuntime { id, update, reply } => {
				let Applied = match self.Tables.Runtime.get_mut(&id) {
					Some(Entry) => {
						update(Arc::make_mut(Entry));

						true
					},

					None => false,
				};

				if Applied {
					self.Publish();
				}

				let _ = reply.send(Applied);
			},

			Command::MigrateRuntime { from_id, to_id, reply } => {
				let Migrated = match self.Tables.Runtime.remove(&from_id) {
					Some(Entry) => {
						let mut Runtime = (*Entry).clone();

						Runtime.Handle = to_id.clone();

						let _ = self
							.Tables
							.Runtime
							.insert(to_id, Arc::new(Runtime));

						true
					},

					None => false,
				};

				if Migrated {
					self.Publish();
				}

				let _ = reply.send(Migrated);
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;

use super::{Command::Command, Snapshot::ReactorSnapshotRowType as Snapshot};
