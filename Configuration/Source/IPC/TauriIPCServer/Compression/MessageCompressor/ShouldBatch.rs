//! # LibraryMountain::IPC::TauriIPCServer::Compression::MessageCompressor::ShouldBatch: true when `MessagesCount` is at least the configured batch size

impl CompressionMessageCompressor {
	/// True when `MessagesCount` is at least the configured batch size.
	pub fn ShouldBatch(&self, MessagesCount: usize) -> bool {
		MessagesCount >= self.BatchSize
	}
}

use super::*;
