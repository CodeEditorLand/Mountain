//! # LibraryMountain::RPC::Cocoon::CocoonService::TreeView::EnqueueTreeViewEmit::TreeViewChannel: batcher state

/// State of the tree-view emit batcher: the sender to the flusher task.
pub(super) struct Struct {

	/// Channel carrying each `(AppHandle, Value)` emit request.
	pub(super) Sender:UnboundedSender<(AppHandle, Value)>,
}

use serde_json::Value;

use tauri::AppHandle;

use tokio::sync::mpsc::UnboundedSender;
