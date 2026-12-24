use super::*;

impl Struct {

	/// Drains queued messages through `ProcessMessageQueue::Fn`.
	pub(in crate::IPC::TauriIPCServer) async fn ProcessMessageQueue(&self) { ProcessMessageQueue::Fn(self).await }
}
