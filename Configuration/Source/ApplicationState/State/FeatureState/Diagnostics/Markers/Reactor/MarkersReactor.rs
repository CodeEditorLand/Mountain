//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::MarkersReactor: MarkersReactor

use std::{collections::HashMap, sync::Arc};

use ::Reactor::{
	Actor::{Outbox, Reactor},
	Latest,
};

use Common::SourceControlManagement::DTO::Group;

use super::{Command::Command, Snapshot::Snapshot};

/// Typed reactor that solely owns the marker-related state.
///
/// The state starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command mutates the owned snapshot,
/// publishes a new immutable `Arc<Snapshot>` through `Reactor::Latest`, then
/// replies so a writer that awaits the reply can immediately observe it.
pub struct MarkersReactor {

	/// The marker state owned by this actor.
	State:Snapshot,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot:Latest<Arc<Snapshot>>,
}

impl MarkersReactor {

	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(Initial:Arc<Snapshot>, Snapshot:Latest<Arc<Snapshot>>) -> Self {
		Self { State:(*Initial).clone(), Snapshot }
	}

	/// Publishes a fresh immutable snapshot of the owned state.
	fn Publish(&self) { self.Snapshot.publish(Arc::new(self.State.clone())); }
}

impl Reactor for MarkersReactor {

	type Command = Command;

	type Event = ();

	fn handle(&mut self, command:Self::Command, _out:&mut Outbox<Self::Event>) {
		match command {
			Command::AddOrUpdateCustomDocument { id, document, reply } => {
				self.State.ActiveCustomDocuments.insert(id, Arc::new(document));

				self.Publish();

				let _ = reply.send(());
			},

			Command::RemoveCustomDocument { id, reply } => {
				self.State.ActiveCustomDocuments.remove(&id);

				self.Publish();

				let _ = reply.send(());
			},

			Command::AddOrUpdateStatusBarItem { id, item, reply } => {
				self.State.ActiveStatusBarItems.insert(id, Arc::new(item));

				self.Publish();

				let _ = reply.send(());
			},

			Command::RemoveStatusBarItem { id, reply } => {
				self.State.ActiveStatusBarItems.remove(&id);

				self.Publish();

				let _ = reply.send(());
			},

			Command::NextProviderHandle { reply } => {
				let Handle =
					self.State.NextSourceControlManagementProviderHandle;

				self.State.NextSourceControlManagementProviderHandle =
					Handle.wrapping_add(1);

				self.Publish();

				let _ = reply.send(Handle);
			},

			Command::SetActiveProvider { handle, reply } => {
				self.State.ActiveSourceControlManagementProvider = handle;

				self.Publish();

				let _ = reply.send(());
			},

			Command::InsertProvider { handle, provider, reply } => {
				self.State
					.SourceControlManagementProviders
					.insert(handle, Arc::new(provider));

				self.Publish();

				let _ = reply.send(());
			},

			Command::UpdateProvider { handle, provider, reply } => {
				self.State
					.SourceControlManagementProviders
					.insert(handle, Arc::new(provider));

				self.Publish();

				let _ = reply.send(());
			},

			Command::RemoveProvider { handle, reply } => {
				self.State.SourceControlManagementProviders.remove(&handle);

				self.Publish();

				let _ = reply.send(());
			},

			Command::InsertGroups { handle, groups, reply } => {
				self.State
					.SourceControlManagementGroups
					.insert(handle, Arc::new(groups));

				self.Publish();

				let _ = reply.send(());
			},

			Command::RemoveGroups { handle, reply } => {
				self.State.SourceControlManagementGroups.remove(&handle);

				self.Publish();

				let _ = reply.send(());
			},

			Command::UpsertGroup { handle, group_id, label, reply } => {
				let Stored = match self
					.State
					.SourceControlManagementGroups
					.get_mut(&handle)

				{
					Some(Groups) => {
						let Groups = Arc::make_mut(Groups);

						let Group = Groups
							.entry(group_id.clone())
							.or_insert_with(|| {
								Group::Struct {
									Identifier:group_id.clone(),
									Label:label.clone(),
									ProviderHandle:handle as u32,
								}
							});

						Group.Label = label;

						Some(Group.clone())
					},

					None => None,
				};

				if Stored.is_some() {
					self.Publish();
				}

				let _ = reply.send(Stored);
			},

			Command::SetGroupResources {
				handle,

				group_id,

				resources,

				reply,
			} => {
				let GroupsForProvider = self
					.State
					.SourceControlManagementResources
					.entry(handle)
					.or_insert_with(|| Arc::new(HashMap::new()));

				Arc::make_mut(GroupsForProvider).insert(group_id, resources);

				self.Publish();

				let _ = reply.send(());
			},
		}
	}
}
