//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardPNG::Fn::Fn: PNG encoder

/// Encode `Width x Height` RGBA8 pixels as PNG bytes.
pub fn Fn(Width: usize, Height: usize, RGBA: &[u8]) -> Vec<u8> {
	if Width == 0 || Height == 0 {
		return Vec::new();
	}

	let Row = Width.saturating_mul(4);

	let mut Raw: Vec<u8> = Vec::with_capacity(Height * (1 + Row));

	for Y in 0..Height {
		Raw.push(0);

		let Start = Y.saturating_mul(Row);

		let End = Start.saturating_add(Row);

		match End <= RGBA.len() {
			true => {
				Raw.extend_from_slice(&RGBA[Start..End]);
			},

			false => {
				Raw.resize(Raw.len() + Row, 0);
			},
		}
	}

	let mut Encoder = flate2::write::ZlibEncoder::new(
		Vec::new(),
		flate2::Compression::default(),
	);

	if Encoder.write_all(&Raw).is_err() {
		return Vec::new();
	}

	let Compressed = match Encoder.finish() {
		Ok(Bytes) => Bytes,

		Err(_) => {
			return Vec::new();
		},
	};

	let mut Out: Vec<u8> = Vec::with_capacity(Compressed.len() + 64);

	Out.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);

	let mut Header: Vec<u8> = Vec::with_capacity(13);

	Header.extend_from_slice(&(Width as u32).to_be_bytes());

	Header.extend_from_slice(&(Height as u32).to_be_bytes());

	// Bit depth 8, colour type 6 (RGBA), compression 0, filter 0, interlace 0.
	Header.extend_from_slice(&[8, 6, 0, 0, 0]);

	Chunk(&mut Out, b"IHDR", &Header);

	Chunk(&mut Out, b"IDAT", &Compressed);

	Chunk(&mut Out, b"IEND", &[]);

	Out
}

use std::io::Write;

use super::Chunk::Fn as Chunk;
