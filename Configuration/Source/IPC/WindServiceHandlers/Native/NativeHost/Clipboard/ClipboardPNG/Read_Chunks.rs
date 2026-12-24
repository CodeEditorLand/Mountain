//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardPNG::Read_Chunks: parse PNG chunks
//!

/// Parses PNG chunks into `(type, data)` views, or `None` when the signature
/// or a chunk boundary is invalid.
pub(super) fn Fn(Png:&[u8]) -> Option<Vec<Chunk_View>> {
	if Png.len() < 8 || &Png[..8] != b"\x89PNG\r\n\x1a\n" {
		return None;
	}

	let mut Out:Vec<Chunk_View> = Vec::new();

	let mut At = 8usize;

	while At + 12 <= Png.len() {
		let Length = u32::from_be_bytes([
			Png[At],
			Png[At + 1],
			Png[At + 2],
			Png[At + 3],
		]) as usize;

		let Kind = [Png[At + 4], Png[At + 5], Png[At + 6], Png[At + 7]];

		let Start = At + 8;

		let End = Start.checked_add(Length)?;

		if End + 4 > Png.len() {
			return None;
		}

		Out.push(Chunk_View { Data:Png[Start..End].to_vec(), Kind });

		At = End + 4;
	}

	Some(Out)
}

use super::Chunk_View::Struct as Chunk_View;
