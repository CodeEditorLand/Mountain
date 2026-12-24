//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardPNG::Chunk: append one PNG chunk
//!

/// Append one PNG chunk: length, type, data, CRC32 over type + data.
pub(super) fn Fn(Out:&mut Vec<u8>, Kind:&[u8; 4], Data:&[u8]) {
	Out.extend_from_slice(&(Data.len() as u32).to_be_bytes());

	Out.extend_from_slice(Kind);

	Out.extend_from_slice(Data);

	let mut Hasher = crc32fast::Hasher::new();

	Hasher.update(Kind);

	Hasher.update(Data);

	Out.extend_from_slice(&Hasher.finalize().to_be_bytes());
}
