//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardPNG::Read_Chunks: parse PNG chunks

/// Parses PNG chunks into `(type, data)` views, or `None` when the signature
/// or a chunk boundary is invalid.
pub(super) fn Fn(PNG:&[u8]) -> Option<Vec<Chunk_View>> {

	if PNG.len() < 8 || &PNG[..8] != b"\x89PNG\r\n\x1a\n" {
		return None;
	}

	let mut Out:Vec<Chunk_View> = Vec::new();

	let mut At = 8usize;

	while PNG.len().saturating_sub(At) >= 12 {
		let Length = u32::from_be_bytes([
			PNG[At],

			PNG[At + 1],

			PNG[At + 2],

			PNG[At + 3],
		]) as usize;

		let Kind = [PNG[At + 4], PNG[At + 5], PNG[At + 6], PNG[At + 7]];

		let Start = At + 8;

		let End = Start.checked_add(Length)?;

		let After = End.checked_add(4)?;

		if After > PNG.len() {
			return None;
		}

		Out.push(Chunk_View { Data:PNG[Start..End].to_vec(), Kind });

		At = After;
	}

	Some(Out)
}

use super::Chunk_View::ClipboardPNGChunk_View as Chunk_View;
