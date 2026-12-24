use super::*;

impl Struct {

	/// Creates a server with empty registries, queues and default permissions.
	pub fn new(app_handle:AppHandle) -> Self {
		dev_log!("ipc", "[TauriIPCServer] Initializing Mountain IPC Server");

		Self {
			app_handle,

			cancel_registry:Arc::new(Mutex::new(HashSet::new())),

			inflight_count:Arc::new(std::sync::atomic::AtomicUsize::new(0)),

			inflight_registry:Arc::new(bbtree::BBTreeMap::new()),

			is_connected:Arc::new(AtomicBool::new(false)),

			listeners:Arc::new(BBTreeMap::new()),

			message_queue:Arc::new(Mutex::new(Vec::new())),

			permission_manager:Arc::new(PermissionManager::with_defaults()),

			settled_registry:Arc::new(Mutex::new(HashSet::new())),
		}
	}
}
