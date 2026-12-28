/// Maximum number of outbound IPC messages retained while the connection is
/// down. Under `ReactorIPC` the queue is a `Reactor::Ring` of this capacity:
/// pushing a message into a full ring evicts the oldest queued message, so
/// the newest messages survive an extended disconnect.
pub(in crate::IPC::TauriIPCServer) const Const:usize =
	Common::Generated::TransportPolicy::TAURI_OUTBOUND_QUEUE_CAPACITY;
