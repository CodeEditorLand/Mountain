//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardPNG::Decode::Fn: PNG decoder

/// Largest accepted width or height; rejects decompression bombs before any
/// allocation scales with the declared dimensions.
const MAX_DIMENSION:usize = 16_384;

/// Largest accepted decoded RGBA output in bytes (64 MiB).
const MAX_OUTPUT_BYTES:usize = 64 * 1024 * 1024;

/// Decode an 8-bit non-interlaced PNG (grey, RGB or RGBA) into RGBA8 pixels:
/// `(width, height, rgba)`. Answers `None` for any other shape, a dimension
/// over `MAX_DIMENSION`, an output over `MAX_OUTPUT_BYTES`, a corrupt stream
/// or one that yields fewer decompressed bytes than the expected scanlines.
/// Decompression is bounded to the expected scanline byte count.
pub fn Fn(PNG:&[u8]) -> Option<(usize, usize, Vec<u8>)> {

	let Chunks = Read_Chunks(PNG)?;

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

	if Bit_Depth != 8
		|| Header.Data[12] != 0
		|| Width == 0
		|| Height == 0
		|| Width > MAX_DIMENSION
		|| Height > MAX_DIMENSION
	{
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

	let Stride = Width.checked_mul(Channels)?;

	let Row_Bytes = Stride.checked_add(1)?;

	let Expected = Height.checked_mul(Row_Bytes)?;

	let Output_Bytes = Width.checked_mul(Height)?.checked_mul(4)?;

	if Output_Bytes > MAX_OUTPUT_BYTES {
		return None;
	}

	let Decoder = flate2::read::ZlibDecoder::new(Compressed.as_slice());

	// Bound decompression to the bytes the declared dimensions need so a
	// small compressed stream cannot expand without limit.
	let mut Limited = std::io::Read::take(Decoder, Expected as u64);

	if std::io::Read::read_to_end(&mut Limited, &mut Raw).is_err() {
		return None;
	}

	if Raw.len() < Expected {
		return None;
	}

	let mut Previous:Vec<u8> = vec![0u8; Stride];

	let mut Current:Vec<u8> = vec![0u8; Stride];

	let mut Out:Vec<u8> = Vec::with_capacity(Output_Bytes);

	for Y in 0..Height {
		let Row_Start = Y * Row_Bytes;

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

use super::{Paeth::Fn as Paeth, Read_Chunks::Fn as Read_Chunks};
