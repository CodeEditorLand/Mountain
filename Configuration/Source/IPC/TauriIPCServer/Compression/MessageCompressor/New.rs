//! # LibraryMountain::IPC::TauriIPCServer::Compression::MessageCompressor::New: creates a compressor with the given gzip level and batch size

impl CompressionMessageCompressor {
	/// Creates a compressor with the given gzip level and batch size.
	pub fn new(CompressionLevel: u32, BatchSize: usize) -> Self {
		Self { BatchSize, CompressionLevel }
	}
}

use super::*;
