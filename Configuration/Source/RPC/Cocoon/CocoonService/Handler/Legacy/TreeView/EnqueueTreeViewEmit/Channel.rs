//! # LibraryMountain::RPC::Cocoon::CocoonService::TreeView::EnqueueTreeViewEmit::Channel: process-wide batcher state

use std::sync::OnceLock;

use super::TreeViewChannel;

/// Process-wide lazy batcher state, initialized on the first emit.
pub(super) static Const:OnceLock<TreeViewChannel::Struct> = OnceLock::new();
