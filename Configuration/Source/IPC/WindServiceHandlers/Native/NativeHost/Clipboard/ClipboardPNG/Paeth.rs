//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardPNG::Paeth: PNG Paeth predictor
//!

/// Paeth predictor (PNG filter type 4).
pub(super) fn Fn(Left:u8, Up:u8, Upper_Left:u8) -> u8 {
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
