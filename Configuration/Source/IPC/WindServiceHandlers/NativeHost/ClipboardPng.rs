//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardPng: encode and decode PNG clipboard images
//!
//! ## Contract
//!
//! - `Fn(<Width>, <Height>, <Rgba>) -> Vec<u8>`: encodes RGBA8 pixels as a PNG
//!   byte stream (signature, `IHDR` bit depth 8 / colour type 6, one `IDAT` of
//!   zlib-compressed unfiltered scanlines, `IEND`); zero width or height
//!   returns an empty vector.
//! - `Decode(<Png>) -> Option<(usize, usize, Vec<u8>)>`: decodes an 8-bit
//!   non-interlaced grey, RGB or RGBA PNG into `(width, height, rgba)`.
//! - `MUST` pad rows missing from a short `Rgba` input with transparent black
//!   rather than truncating the PNG.
//! - Refuses an encoder write/finish failure by returning an empty vector and
//!   an unsupported or corrupt PNG by returning `None` (mechanism: empty `Vec`
//!   and `Option`).
//!
//! ## Limits
//!
//! - Does not verify PNG CRCs; `Decode` does not support palette, 16-bit or
//!   interlaced images and ignores chunk order beyond finding `IHDR` and
//!   concatenating `IDAT`.
//!
//! Because: `arboard` hands back raw RGBA8 and the workbench's `readImage`
//! expects PNG bytes; the workspace has no PNG crate.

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

/// One PNG chunk: `(type, data)`.
struct Chunk_View {
	/// Chunk type code, four ASCII bytes.
	Kind:[u8; 4],

	/// Chunk payload bytes.
	Data:Vec<u8>,
}

/// Parses PNG chunks into `(type, data)` views, or `None` when the signature
/// or a chunk boundary is invalid.
fn Read_Chunks(Png:&[u8]) -> Option<Vec<Chunk_View>> {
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

/// Paeth predictor (PNG filter type 4).
fn Paeth(Left:u8, Up:u8, Upper_Left:u8) -> u8 {
	let P = Left as i32 + Up as i32 - Upper_Left as i32;

	let Pa = (P - Left as i32).abs();

	let Pb = (P - Up as i32).abs();

	let Pc = (P - Upper_Left as i32).abs();

	match Pa <= Pb && Pa <= Pc {
		true => Left,

		false => {
			match Pb <= Pc {
				true => Up,

				false => Upper_Left,
			}
		},
	}
}

/// Decode an 8-bit non-interlaced PNG (grey, RGB or RGBA) into RGBA8 pixels:
/// `(width, height, rgba)`. Answers `None` for any other shape or a corrupt
/// stream.
pub fn Decode(Png:&[u8]) -> Option<(usize, usize, Vec<u8>)> {
	let Chunks = Read_Chunks(Png)?;

	let Header = Chunks.iter().find(|Each| &Each.Kind == b"IHDR")?;

	if Header.Data.len() < 13 {
		return None;
	}

	let Width = u32::from_be_bytes([
		Header.Data[0],
		Header.Data[1],
		Header.Data[2],
		Header.Data[3],
	]) as usize;

	let Height = u32::from_be_bytes([
		Header.Data[4],
		Header.Data[5],
		Header.Data[6],
		Header.Data[7],
	]) as usize;

	let Bit_Depth = Header.Data[8];

	let Color_Type = Header.Data[9];

	let Interlace = Header.Data[12];

	if Bit_Depth != 8 || Interlace != 0 || Width == 0 || Height == 0 {
		return None;
	}

	let Channels = match Color_Type {
		0 => 1usize,

		2 => 3usize,

		6 => 4usize,

		_ => {
			return None;
		},
	};

	let mut Compressed:Vec<u8> = Vec::new();

	for Each in &Chunks {
		if &Each.Kind == b"IDAT" {
			Compressed.extend_from_slice(&Each.Data);
		}
	}

	let mut Raw:Vec<u8> = Vec::new();

	let mut Decoder = flate2::read::ZlibDecoder::new(Compressed.as_slice());

	if std::io::Read::read_to_end(&mut Decoder, &mut Raw).is_err() {
		return None;
	}

	let Stride = Width * Channels;

	if Raw.len() < Height * (Stride + 1) {
		return None;
	}

	let mut Previous:Vec<u8> = vec![0u8; Stride];

	let mut Current:Vec<u8> = vec![0u8; Stride];

	let mut Out:Vec<u8> = Vec::with_capacity(Width * Height * 4);

	for Y in 0..Height {
		let Row_Start = Y * (Stride + 1);

		let Filter = Raw[Row_Start];

		let Source = &Raw[Row_Start + 1..Row_Start + 1 + Stride];

		for X in 0..Stride {
			let Left = if X >= Channels { Current[X - Channels] } else { 0 };

			let Up = Previous[X];

			let Upper_Left =
				if X >= Channels { Previous[X - Channels] } else { 0 };

			Current[X] = match Filter {
				0 => Source[X],

				1 => Source[X].wrapping_add(Left),

				2 => Source[X].wrapping_add(Up),

				3 => {
					Source[X]
						.wrapping_add((((Left as u16) + (Up as u16)) / 2) as u8)
				},

				4 => Source[X].wrapping_add(Paeth(Left, Up, Upper_Left)),

				_ => {
					return None;
				},
			};
		}

		match Channels {
			4 => Out.extend_from_slice(&Current),

			3 => {
				for X in 0..Width {
					Out.extend_from_slice(&Current[X * 3..X * 3 + 3]);

					Out.push(255);
				}
			},

			_ => {
				for X in 0..Width {
					let Grey = Current[X];

					Out.extend_from_slice(&[Grey, Grey, Grey, 255]);
				}
			},
		}

		std::mem::swap(&mut Previous, &mut Current);
	}

	Some((Width, Height, Out))
}
