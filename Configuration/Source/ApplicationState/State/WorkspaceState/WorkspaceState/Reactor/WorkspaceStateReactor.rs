//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::WorkspaceStateReactor: WorkspaceStateReactor

/// Typed reactor that solely owns the workspace aggregate.
///
/// The aggregate starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command computes its result against the
/// actor-owned aggregate, swaps in a new immutable `Arc<Snapshot>` and
/// publishes it to the shared `Latest` before replying.
pub struct WorkspaceStateReactor {
	/// The workspace aggregate owned by this actor.
	State: Arc<Snapshot>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<Snapshot>>,
}

impl WorkspaceStateReactor {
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

impl Reactor for WorkspaceStateReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::ReplaceFolders { folders, reply } => {
				let Old = self.State.WorkSpaceFolders.clone();

				let OldURIs: BBTreeSet<String> =
					Old.iter().map(|Folder| Folder.URI.to_string()).collect();

				let NewURIs: BBTreeSet<String> = folders
					.iter()
					.map(|Folder| Folder.URI.to_string())
					.collect();

				let Added: Vec<WorkSpaceFolderStateDTO> = folders
					.iter()
					.filter(|Folder| !OldURIs.contains(&Folder.URI.to_string()))
					.cloned()
					.collect();

				let mut Next = (*self.State).clone();

				Next.WorkSpaceFolders = folders;

				self.Publish(Next);

				let _ = reply.send((Added, {
					let Eliminated: Vec<WorkSpaceFolderStateDTO> = Old
						.iter()
						.filter(|Folder| {
							!NewURIs.contains(&Folder.URI.to_string())
						})
						.cloned()
						.collect();

					Eliminated
				}));
			},

			Command::SetTrusted { trusted, reply } => {
				let mut Next = (*self.State).clone();

				Next.IsTrusted = trusted;

				self.Publish(Next);

				let _ = reply.send(());
			},

			Command::SetConfigurationPath { path, reply } => {
				let mut Next = (*self.State).clone();

				Next.WorkSpaceConfigurationPath = path;

				self.Publish(Next);

				let _ = reply.send(());
			},

			Command::SetActiveDocumentURI { uri, reply } => {
				let mut Next = (*self.State).clone();

				Next.ActiveDocumentURI = uri;

				self.Publish(Next);

				let _ = reply.send(());
			},

			Command::SetWindowState { state, reply } => {
				let mut Next = (*self.State).clone();

				Next.WindowState = state;

				self.Publish(Next);

				let _ = reply.send(());
			},

			Command::SetWindowFocused { focused, reply } => {
				let Previous: WindowStateDTO = self.State.WindowState.clone();

				let mut WindowState = Previous.clone();

				WindowState.IsFocused = focused;

				WindowState.IsActive = focused;

				let Transition = WindowFocusTransition {
					ActiveChanged: Previous.IsActive != WindowState.IsActive,

					FocusedChanged: Previous.IsFocused != WindowState.IsFocused,

					State: WindowState.clone(),
				};

				let mut Next = (*self.State).clone();

				Next.WindowState = WindowState;

				self.Publish(Next);

				let _ = reply.send(Transition);
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use bbtree::unsync::BBTreeSet;

use super::{Command::Command, Snapshot::ReactorSnapshotRowType as Snapshot};
use crate::ApplicationState::{
	DTO::{
		Surface::WindowStateDTO::SurfaceWindowStateDTORowType as WindowStateDTO,
		Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	},
	State::WorkspaceState::WorkspaceState::WindowFocusTransition::WorkspaceStateWindowFocusTransition as WindowFocusTransition,
};
