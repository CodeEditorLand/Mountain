impl Struct {

	/// Creates a server with empty registries, default permissions and an
	/// empty outbound queue: an unbounded `Vec` by default, or a bounded
	/// drop-oldest `Reactor::Ring` of `MaxQueuedMessages::Const` slots under
	/// `ReactorIPC`.
	pub fn new(app_handle:AppHandle) -> Self {
		dev_log!("ipc", "[TauriIPCServer] Initializing Mountain IPC Server");

		#[cfg(feature = "ReactorIPC")]
		let message_queue =
			Arc::new(Mutex::new(Reactor::Ring::new(MaxQueuedMessages::Const)));

		#[cfg(not(feature = "ReactorIPC"))]
		let message_queue = Arc::new(Mutex::new(Vec::new()));

		Self {
			app_handle,

			cancel_registry:Arc::new(Mutex::new(
				bbtree::unsync::BBTreeSet::new(),
			)),

			inflight_count:Arc::new(std::sync::atomic::AtomicUsize::new(0)),

			inflight_registry:Arc::new(bbtree::BBTreeMap::new()),

			is_connected:Arc::new(AtomicBool::new(false)),

			listeners:Arc::new(BBTreeMap::new()),

			message_queue,

			permission_manager:Arc::new(PermissionManager::with_defaults()),

			settled_registry:Arc::new(Mutex::new(
				bbtree::unsync::BBTreeSet::new(),
			)),
		}
	}
}

use super::*;
