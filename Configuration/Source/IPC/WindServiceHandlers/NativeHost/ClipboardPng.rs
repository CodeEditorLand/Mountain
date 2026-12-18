//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardPng
//!
//! ## What this is
//!
//! A minimal PNG encoder for clipboard images: RGBA8 pixels in, a PNG byte
//! stream out (signature, `IHDR` with bit depth 8 / colour type 6, one
//! `IDAT` of zlib-compressed unfiltered scanlines, `IEND`). The CRC32 and
//! zlib pieces are `crc32fast` and `flate2`.
//!
//! ## Why it exists
//!
//! `arboard` hands back raw RGBA8 and the workbench's `readImage` expects PNG
//! bytes; the workspace has no PNG crate, and this encoder is the whole of
//! what the one caller needs.
//!
//! ## What it refuses
//!
//! - An image whose byte length does not cover `width * height * 4`: the
//!   missing rows are written transparent black, never a truncated file.
//! - An encoder failure: an empty buffer (a zero-length PNG is not valid, so
//!   the caller sees no image).

use std::io::Write;

/// Append one PNG chunk: length, type, data, CRC32 over type + data.
fn Chunk(Out:&mut Vec<u8>, Kind:&[u8; 4], Data:&[u8]) {
	Out.extend_from_slice(&(Data.len() as u32).to_be_bytes());

	Out.extend_from_slice(Kind);

	Out.extend_from_slice(Data);

	let mut Hasher = crc32fast::Hasher::new();

	Hasher.update(Kind);

	Hasher.update(Data);

	Out.extend_from_slice(&Hasher.finalize().to_be_bytes());
}

/// Encode `Width x Height` RGBA8 pixels as PNG bytes.
pub fn Fn(Width:usize, Height:usize, Rgba:&[u8]) -> Vec<u8> {
	if Width == 0 || Height == 0 {
		return Vec::new();
	}

	let Row = Width.saturating_mul(4);

	let mut Raw:Vec<u8> = Vec::with_capacity(Height * (1 + Row));

	for Y in 0..Height {
		Raw.push(0);

		let Start = Y.saturating_mul(Row);

		let End = Start.saturating_add(Row);

		match End <= Rgba.len() {
			true => {
				Raw.extend_from_slice(&Rgba[Start..End]);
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

	let mut Out:Vec<u8> = Vec::with_capacity(Compressed.len() + 64);

	Out.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);

	let mut Header:Vec<u8> = Vec::with_capacity(13);

	Header.extend_from_slice(&(Width as u32).to_be_bytes());

	Header.extend_from_slice(&(Height as u32).to_be_bytes());

	// Bit depth 8, colour type 6 (RGBA), compression 0, filter 0, interlace 0.
	Header.extend_from_slice(&[8, 6, 0, 0, 0]);

	Chunk(&mut Out, b"IHDR", &Header);

	Chunk(&mut Out, b"IDAT", &Compressed);

	Chunk(&mut Out, b"IEND", &[]);

	Out
}
