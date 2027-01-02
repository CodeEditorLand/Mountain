//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Handle: Handle

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	Snapshot::ReactorSnapshotRowType as Snapshot,
	WebviewsReactor::WebviewsReactor,
};

/// Bounded capacity of the webviews actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the webviews reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The four webview tables are never behind a
/// blocking mutex: the actor owns them once started and readers borrow the
/// latest immutable snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the four webview tables.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot has all four tables empty.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `WebviewState::default()` in synchronous tests). The
	/// actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Snapshot::new())),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the tables are not cloned; the closure borrows
	/// the snapshot directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&Snapshot) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &Snapshot = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<Snapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Inserts or replaces an active webview through the owning actor.
	pub async fn AddOrUpdate(&self, id: String, webview: WebviewStateDTO) {
		let _ = self
			.Dispatch(|reply| Command::AddOrUpdate { id, webview, reply })
			.await;
	}

	/// Removes an active webview through the owning actor.
	pub async fn Remove(&self, id: &str) {
		let _ = self
			.Dispatch(|reply| Command::Remove { id: id.to_string(), reply })
			.await;
	}

	/// Drops every active webview through the owning actor.
	pub async fn Clear(&self) {
		let _ = self.Dispatch(|reply| Command::Clear { reply }).await;
	}

	/// Marks an existing webview ready through the owning actor; reports
	/// whether the panel existed.
	pub async fn MarkReady(&self, id: &str) -> bool {
		self.Dispatch(|reply| Command::MarkReady { id: id.to_string(), reply })
			.await
			.unwrap_or(false)
	}

	/// Stores an existing webview's last HTML through the owning actor;
	/// reports whether the panel existed.
	pub async fn SetHTML(&self, id: &str, html: String) -> bool {
		self.Dispatch(|reply| {
			Command::SetHTML { id: id.to_string(), html, reply }
		})
		.await
		.unwrap_or(false)
	}

	/// Updates an existing webview's title through the owning actor.
	pub async fn SetTitle(&self, id: &str, title: String) {
		let _ = self
			.Dispatch(|reply| {
				Command::SetTitle { id: id.to_string(), title, reply }
			})
			.await;
	}

	/// Sets an existing webview's visibility flag through the owning actor.
	pub async fn SetVisible(&self, id: &str, visible: bool) {
		let _ = self
			.Dispatch(|reply| {
				Command::SetVisible { id: id.to_string(), visible, reply }
			})
			.await;
	}

	/// Stores a view provider registration through the owning actor.
	pub async fn RegisterViewProvider(
		&self,

		view_id: String,

		registration: WebviewProviderRegistration,
	) {
		let _ = self
			.Dispatch(|reply| {
				Command::RegisterViewProvider { view_id, registration, reply }
			})
			.await;
	}

	/// Removes and returns a view provider registration through the owning
	/// actor.
	pub async fn UnregisterViewProvider(
		&self,

		view_id: &str,
	) -> Option<WebviewProviderRegistration> {
		self.Dispatch(|reply| {
			Command::UnregisterViewProvider {
				view_id: view_id.to_string(),
				reply,
			}
		})
		.await
		.flatten()
	}

	/// Stores a panel serializer registration through the owning actor.
	pub async fn RegisterSerializer(
		&self,

		view_type: String,

		registration: WebviewProviderRegistration,
	) {
		let _ = self
			.Dispatch(|reply| {
				Command::RegisterSerializer { view_type, registration, reply }
			})
			.await;
	}

	/// Removes and returns a panel serializer registration through the owning
	/// actor.
	pub async fn UnregisterSerializer(
		&self,

		view_type: &str,
	) -> Option<WebviewProviderRegistration> {
		self.Dispatch(|reply| {
			Command::UnregisterSerializer {
				view_type: view_type.to_string(),
				reply,
			}
		})
		.await
		.flatten()
	}

	/// Stores a runtime entry through the owning actor.
	pub async fn SetRuntime(&self, id: String, runtime: WebviewRuntime) {
		let _ = self
			.Dispatch(|reply| Command::SetRuntime { id, runtime, reply })
			.await;
	}

	/// Removes and returns a runtime entry through the owning actor.
	pub async fn RemoveRuntime(&self, id: &str) -> Option<WebviewRuntime> {
		self.Dispatch(|reply| {
			Command::RemoveRuntime { id: id.to_string(), reply }
		})
		.await
		.flatten()
	}

	/// Applies `Update` to an existing runtime entry through the owning actor;
	/// reports whether the entry existed.
	pub async fn UpdateRuntime(
		&self,

		id: &str,

		update: impl FnOnce(&mut WebviewRuntime) + Send + 'static,
	) -> bool {
		self.Dispatch(|reply| {
			Command::UpdateRuntime {
				id: id.to_string(),
				update: Box::new(update),
				reply,
			}
		})
		.await
		.unwrap_or(false)
	}

	/// Moves one runtime entry from `from_id` to `to_id` through the owning
	/// actor; reports whether a source entry existed.
	pub async fn MigrateRuntime(&self, from_id: &str, to_id: &str) -> bool {
		self.Dispatch(|reply| {
			Command::MigrateRuntime {
				from_id: from_id.to_string(),
				to_id: to_id.to_string(),
				reply,
			}
		})
		.await
		.unwrap_or(false)
	}

	/// Serializes one write through the ordering gate, sends the command built
	/// from `Build` to the actor, and waits for its reply.
	///
	/// Returns `None` when the actor is not accepting commands (closed) or the
	/// reply channel was dropped.
	async fn Dispatch<R>(
		&self,

		Build: impl FnOnce(oneshot::Sender<R>) -> Command,
	) -> Option<R>
	where
		R: Send + 'static, {
		let _Gate = self.WriteGate.lock().await;

		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"extensions",
				"warn: [Webviews] Webviews reactor is not accepting commands; \
				 write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the aggregate's actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						WebviewsReactor::new(Initial, self.Snapshot.clone()),
						CommandCapacity,
						|_Event: ()| {},
					);

					Actor
				}
			})
			.await
	}
}

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::{
			WebviewProviderRegistration::WebviewsWebviewProviderRegistration as WebviewProviderRegistration,
			WebviewRuntime::WebviewsWebviewRuntime as WebviewRuntime,
		},
	},
	dev_log,
};