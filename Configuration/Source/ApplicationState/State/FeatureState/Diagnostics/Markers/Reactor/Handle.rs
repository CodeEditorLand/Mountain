//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Handle: Handle

use std::{collections::HashMap, sync::Arc};

use ::Reactor::{
	Actor::{ReactorHandle, spawn},
	Latest,
};

use Common::{
	SourceControlManagement::DTO::{Group, Provider, Resource},
	StatusBar::DTO::Struct as StatusBarDTO,
};

use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	MarkersReactor::MarkersReactor,
	Snapshot::Snapshot,
};

use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO;

/// Bounded capacity of the markers actor's command mailbox.
pub(super) const CommandCapacity:usize = 64;

/// Cheaply cloneable handle to the markers reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. Marker state is never behind a blocking
/// mutex: the actor owns it once started and readers borrow the latest
/// immutable `Arc<Snapshot>`.
#[derive(Clone)]
pub struct Handle {

	/// Latest immutable snapshot of the marker state.
	Snapshot:Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor:Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate:Arc<AsyncMutex<()>>,
}

impl Handle {

	/// Creates a handle whose snapshot is empty marker state: next SCM
	/// provider handle 1, active provider 0.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `MarkerState::default()` in synchronous tests). The
	/// actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot:Latest::new(Arc::new(Snapshot {
				ActiveCustomDocuments:Default::default(),
				ActiveStatusBarItems:Default::default(),
				SourceControlManagementProviders:Default::default(),
				SourceControlManagementGroups:Default::default(),
				SourceControlManagementResources:Default::default(),
				NextSourceControlManagementProviderHandle:1,
				ActiveSourceControlManagementProvider:0,
			})),

			Actor:Arc::new(OnceCell::new()),

			WriteGate:Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the state is not cloned; the closure borrows the
	/// snapshot directly for its duration.
	pub fn Read<R>(&self, Access:impl FnOnce(&Snapshot) -> R) -> R {
		let Current = self.Snapshot.borrow();

		let State:&Snapshot = &**Current;

		Access(State)
	}

	/// Returns a cheap `Arc` clone of the latest immutable snapshot.
	pub fn Snapshot(&self) -> Arc<Snapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Runs `Access` with the latest snapshot's provider for `handle`.
	pub fn ReadProvider<R>(
		&self,

		handle:u64,

		Access:impl FnOnce(&Provider::Struct) -> R,
	) -> Option<R> {
		let Snapshot = self.Snapshot.borrow();

		Snapshot
			.SourceControlManagementProviders
			.get(&handle)
			.map(|Provider| Access(Provider.as_ref()))
	}

	/// Runs `Access` with the latest snapshot's group map for `handle`.
	pub fn ReadGroupMap<R>(
		&self,

		handle:u64,

		Access:impl FnOnce(&HashMap<String, Group::Struct>) -> R,
	) -> Option<R> {
		let Snapshot = self.Snapshot.borrow();

		Snapshot
			.SourceControlManagementGroups
			.get(&handle)
			.map(|Groups| Access(Groups.as_ref()))
	}

	/// Runs `Access` with the latest snapshot's resource map for `handle`.
	pub fn ReadResourceMap<R>(
		&self,

		handle:u64,

		Access:impl FnOnce(&HashMap<String, Vec<Resource::Struct>>) -> R,
	) -> Option<R> {
		let Snapshot = self.Snapshot.borrow();

		Snapshot
			.SourceControlManagementResources
			.get(&handle)
			.map(|Resources| Access(Resources.as_ref()))
	}

	/// Runs `Access` with every provider in ascending handle order.
	pub fn Providers<R>(
		&self,

		Access:impl FnOnce(
			&std::collections::BTreeMap<u64, Arc<Provider::Struct>>,
		) -> R,
	) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access(&Snapshot.SourceControlManagementProviders)
	}

	/// Runs `Access` with every provider's group map in ascending handle
	/// order.
	pub fn Groups<R>(
		&self,

		Access:impl FnOnce(
			&std::collections::BTreeMap<
				u64,

				Arc<HashMap<String, Group::Struct>>,

			>,
		) -> R,
	) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access(&Snapshot.SourceControlManagementGroups)
	}

	/// Runs `Access` with every provider's resource map in ascending handle
	/// order.
	pub fn Resources<R>(
		&self,

		Access:impl FnOnce(
			&std::collections::BTreeMap<
				u64,

				Arc<HashMap<String, Vec<Resource::Struct>>>,

			>,
		) -> R,
	) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access(&Snapshot.SourceControlManagementResources)
	}

	/// Returns the currently active SCM provider handle.
	pub fn ActiveProvider(&self) -> u32 {
		let Snapshot = self.Snapshot.borrow();

		Snapshot.ActiveSourceControlManagementProvider
	}

	/// Inserts or replaces a custom document through the owning actor.
	pub async fn AddOrUpdateCustomDocument(
		&self,

		id:String,

		document:CustomDocumentStateDTO,
	) {
		let _ = self
			.Dispatch(|reply| {
				Command::AddOrUpdateCustomDocument { id, document, reply }
			})
			.await;
	}

	/// Removes a custom document by ID through the owning actor.
	pub async fn RemoveCustomDocument(&self, id:&str) {
		let _ = self
			.Dispatch(|reply| {
				Command::RemoveCustomDocument { id:id.to_string(), reply }
			})
			.await;
	}

	/// Inserts or replaces a status bar item through the owning actor.
	pub async fn AddOrUpdateStatusBarItem(&self, id:String, item:StatusBarDTO) {
		let _ = self
			.Dispatch(|reply| {
				Command::AddOrUpdateStatusBarItem { id, item, reply }
			})
			.await;
	}

	/// Removes a status bar item by ID through the owning actor.
	pub async fn RemoveStatusBarItem(&self, id:&str) {
		let _ = self
			.Dispatch(|reply| {
				Command::RemoveStatusBarItem { id:id.to_string(), reply }
			})
			.await;
	}

	/// Returns the current SCM provider handle counter and increments it
	/// through the owning actor.
	pub async fn NextProviderHandle(&self) -> u32 {
		self.Dispatch(|reply| Command::NextProviderHandle { reply })
			.await
			.unwrap_or(0)
	}

	/// Records the active SCM provider handle through the owning actor.
	pub async fn SetActiveProvider(&self, handle:u32) {
		let _ = self
			.Dispatch(|reply| Command::SetActiveProvider { handle, reply })
			.await;
	}

	/// Inserts or replaces an SCM provider through the owning actor.
	pub async fn InsertProvider(&self, handle:u64, provider:Provider::Struct) {
		let _ = self
			.Dispatch(|reply| {
				Command::InsertProvider { handle, provider, reply }
			})
			.await;
	}

	/// Reads the latest provider snapshot, applies `Transform` to a clone and
	/// replaces the provider through the owning actor.
	///
	/// Returns `None` without calling `Transform` when the provider is absent;
	/// otherwise returns the updated provider. The read-modify-write sequence
	/// is serialized with other writes issued through this handle and its
	/// clones.
	pub async fn UpdateProvider<Transform>(
		&self,

		handle:u64,

		Transform:Transform,
	) -> Option<Provider::Struct>
	where
		Transform: FnOnce(&mut Provider::Struct) + Send, {
		let _Gate = self.WriteGate.lock().await;

		let (Provider, Updated) = {
			let Current = self.Snapshot();

			let mut Provider =
				(**Current.SourceControlManagementProviders.get(&handle)?)
					.clone();

			Transform(&mut Provider);

			let Updated = Provider.clone();

			(Provider, Updated)
		};

		self.SendOrdered(|reply| {
			Command::UpdateProvider { handle, provider:Provider, reply }
		})
		.await;

		Some(Updated)
	}

	/// Removes an SCM provider by handle through the owning actor.
	pub async fn RemoveProvider(&self, handle:u64) {
		let _ = self
			.Dispatch(|reply| Command::RemoveProvider { handle, reply })
			.await;
	}

	/// Replaces a provider's group map through the owning actor.
	pub async fn InsertGroups(
		&self,

		handle:u64,

		groups:HashMap<String, Group::Struct>,
	) {
		let _ = self
			.Dispatch(|reply| Command::InsertGroups { handle, groups, reply })
			.await;
	}

	/// Removes a provider's group map through the owning actor.
	pub async fn RemoveGroups(&self, handle:u64) {
		let _ = self
			.Dispatch(|reply| Command::RemoveGroups { handle, reply })
			.await;
	}

	/// Upserts one group under an existing provider and returns the stored
	/// group, or `None` when the provider handle is unknown.
	pub async fn UpsertGroup(
		&self,

		handle:u64,

		group_id:String,

		label:String,
	) -> Option<Group::Struct> {
		self.Dispatch(|reply| {
			Command::UpsertGroup { handle, group_id, label, reply }
		})
		.await
		.flatten()
	}

	/// Replaces one group's resource list under a provider through the owning
	/// actor.
	pub async fn SetGroupResources(
		&self,

		handle:u64,

		group_id:String,

		resources:Vec<Resource::Struct>,
	) {
		let _ = self
			.Dispatch(|reply| {
				Command::SetGroupResources {
					handle,
					group_id,
					resources,
					reply,
				}
			})
			.await;
	}

	/// Serializes one write through the ordering gate, sends the command built
	/// from `Build` to the actor, and waits for its reply.
	///
	/// Returns `None` when the actor is not accepting commands (closed) or the
	/// reply channel was dropped.
	async fn Dispatch<R>(
		&self,

		Build:impl FnOnce(oneshot::Sender<R>) -> Command,
	) -> Option<R>
	where
		R: Send + 'static, {
		let _Gate = self.WriteGate.lock().await;

		self.SendOrdered(Build).await
	}

	/// Sends one command to the already-started (or starting) actor and waits
	/// for its reply. Callers hold the write-ordering gate.
	async fn SendOrdered<R>(
		&self,

		Build:impl FnOnce(oneshot::Sender<R>) -> Command,
	) -> Option<R>
	where
		R: Send + 'static, {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"extensions",

				"warn: [MarkerState] Markers reactor is not accepting commands; \
				 write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let ActorSnapshot = self.Snapshot.clone();

					let (Actor, _Task) = spawn(
						MarkersReactor::new(Initial, ActorSnapshot),

						CommandCapacity,

						|_Event:()| {},
					);

					Actor
				}
			})
			.await
	}
}

use crate::dev_log;
