//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardPNG::Chunk_View: one parsed PNG chunk

/// One PNG chunk: `(type, data)`.
pub(super) struct ClipboardPNGChunk_View {
	/// Chunk type code, four ASCII bytes.
	pub(super) Kind: [u8; 4],

	/// Chunk payload bytes.
	pub(super) Data: Vec<u8>,
}
