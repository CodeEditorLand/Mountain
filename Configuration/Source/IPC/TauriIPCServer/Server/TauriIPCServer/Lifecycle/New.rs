//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Lifecycle::New: creates a server with empty registries, default permissions and an empty drop-oldest outbound queue of `MaxQueuedMessages::Const` slots

impl ServerTauriIPCServer {
	/// Creates a server with empty registries, default permissions and an
	/// empty bounded drop-oldest `Reactor::Ring` outbound queue of
	/// `MaxQueuedMessages::Const` slots.
	pub fn new(app_handle: AppHandle) -> Self {
		dev_log!("ipc", "[TauriIPCServer] Initializing Mountain IPC Server");

		let message_queue =
			Arc::new(Mutex::new(Reactor::Ring::Ring::new(MaxQueuedMessages::Const)));

		Self {
			app_handle,

			cancel_registry: Arc::new(Mutex::new(
				bbtree::unsync::BBTreeSet::new(),
			)),

			inflight_count: Arc::new(std::sync::atomic::AtomicUsize::new(0)),

			inflight_registry: Arc::new(bbtree::BBTreeMap::new()),

			is_connected: Arc::new(AtomicBool::new(false)),

			listeners: Arc::new(BBTreeMap::new()),

			message_queue,

			permission_manager: Arc::new(PermissionManager::with_defaults()),

			settled_registry: Arc::new(Mutex::new(
				bbtree::unsync::BBTreeSet::new(),
			)),
		}
	}
}

use super::*;