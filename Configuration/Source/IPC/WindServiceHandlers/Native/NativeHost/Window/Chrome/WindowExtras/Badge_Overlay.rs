//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Badge_Overlay: taskbar overlay badge icon
//!
//! ## Contract
//!
//! - `Count(Count) -> (Rgba, Width, Height)`: renders a 32x32 RGBA taskbar
//!   overlay icon: a red disc with the decimal count in white; counts above
//!   `99` render as `"99+"` and counts `<= 0` render the plain disc.
//! - `Dot() -> (Rgba, Width, Height)`: renders a 32x32 RGBA red disc with a
//!   white centre dot, used for non-numeric badge labels.
//! - Pixels are row-major RGBA (`[r, g, b, a]`), alpha-antialiased at the disc
//!   edge; pixels outside the disc are fully transparent.
//!
//! ## Limits
//!
//! - A tiny built-in 3x5 bitmap font covers digits and `+` only; text labels
//!   cannot be drawn and fall back to `Dot`.
//! - Purely a pixel generator; `Set_Application_Badge` owns handing the image
//!   to the taskbar.

/// One 3x5 glyph row mask (bit 2 = leftmost column).
fn Glyph(Character:char) -> Option<[[u8; 3]; 5]> {
	let Rows:[[u8; 3]; 5] = match Character {
		'0' => [[1, 1, 1], [1, 0, 1], [1, 0, 1], [1, 0, 1], [1, 1, 1]],

		'1' => [[0, 1, 0], [1, 1, 0], [0, 1, 0], [0, 1, 0], [1, 1, 1]],

		'2' => [[1, 1, 1], [0, 0, 1], [1, 1, 1], [1, 0, 0], [1, 1, 1]],

		'3' => [[1, 1, 1], [0, 0, 1], [1, 1, 1], [0, 0, 1], [1, 1, 1]],

		'4' => [[1, 0, 1], [1, 0, 1], [1, 1, 1], [0, 0, 1], [0, 0, 1]],

		'5' => [[1, 1, 1], [1, 0, 0], [1, 1, 1], [0, 0, 1], [1, 1, 1]],

		'6' => [[1, 1, 1], [1, 0, 0], [1, 1, 1], [1, 0, 1], [1, 1, 1]],

		'7' => [[1, 1, 1], [0, 0, 1], [0, 1, 0], [0, 1, 0], [0, 1, 0]],

		'8' => [[1, 1, 1], [1, 0, 1], [1, 1, 1], [1, 0, 1], [1, 1, 1]],

		'9' => [[1, 1, 1], [1, 0, 1], [1, 1, 1], [0, 0, 1], [1, 1, 1]],

		'+' => [[0, 0, 0], [0, 1, 0], [1, 1, 1], [0, 1, 0], [0, 0, 0]],

		'-' => [[0, 0, 0], [0, 0, 0], [1, 1, 1], [0, 0, 0], [0, 0, 0]],

		_ => return None,
	};

	Some(Rows)
}

/// The label rendered for a numeric count (`99+` above two digits).
fn Label(Count:i64) -> String {
	if Count <= 0 {
		String::new()
	} else if Count > 99 {
		String::from("99+")
	} else {
		Count.to_string()
	}
}

/// Builds the 32x32 RGBA overlay image for `Text` (empty renders the plain
/// disc, no glyphs).
fn Render(Text:&str, Dot:bool) -> (Vec<u8>, u32, u32) {
	const Size:i32 = 32;

	let Center = (Size as f32 - 1.0) / 2.0;

	let Radius = 15.0f32;

	let mut Rgba = vec![0u8; (Size * Size * 4) as usize];

	// Solid red disc with a one-pixel alpha ramp at the edge.
	for Y in 0..Size {
		for X in 0..Size {
			let Dx = X as f32 - Center;

			let Dy = Y as f32 - Center;

			let Distance = (Dx * Dx + Dy * Dy).sqrt();

			if Distance > Radius + 1.0 {
				continue;
			}

			let Alpha = if Distance <= Radius - 0.5 {
				255u8
			} else {
				(((Radius + 0.5 - Distance).clamp(0.0, 1.0)) * 255.0) as u8
			};

			let Index = ((Y * Size + X) * 4) as usize;

			Rgba[Index] = 204;

			Rgba[Index + 1] = 32;

			Rgba[Index + 2] = 32;

			Rgba[Index + 3] = Alpha;
		}
	}

	if Dot {
		// White centre dot (radius 5) for non-numeric labels.
		for Y in 0..Size {
			for X in 0..Size {
				let Dx = X as f32 - Center;

				let Dy = Y as f32 - Center;

				if Dx * Dx + Dy * Dy <= 25.0 {
					let Index = ((Y * Size + X) * 4) as usize;

					Rgba[Index] = 255;

					Rgba[Index + 1] = 255;

					Rgba[Index + 2] = 255;
				}
			}
		}

		return (Rgba, Size as u32, Size as u32);
	}

	let Glyphs:Vec<[[u8; 3]; 5]> = Text.chars().filter_map(Glyph).collect();

	if Glyphs.is_empty() {
		return (Rgba, Size as u32, Size as u32);
	}

	let Scale:i32 = if Glyphs.len() <= 2 { 4 } else { 2 };

	let Glyph_Width = 3 * Scale;

	let Glyph_Height = 5 * Scale;

	let Gap = Scale;

	let Total_Width =
		Glyphs.len() as i32 * Glyph_Width + (Glyphs.len() as i32 - 1) * Gap;

	let Origin_X = (Size - Total_Width) / 2;

	let Origin_Y = (Size - Glyph_Height) / 2;

	for (Index, Rows) in Glyphs.iter().enumerate() {
		let Base_X = Origin_X + Index as i32 * (Glyph_Width + Gap);

		for (Row, Columns) in Rows.iter().enumerate() {
			for (Column, Filled) in Columns.iter().enumerate() {
				if *Filled == 0 {
					continue;
				}

				for Sy in 0..Scale {
					for Sx in 0..Scale {
						let X = Base_X + Column as i32 * Scale + Sx;

						let Y = Origin_Y + Row as i32 * Scale + Sy;

						if X < 0 || Y < 0 || X >= Size || Y >= Size {
							continue;
						}

						let Index = ((Y * Size + X) * 4) as usize;

						Rgba[Index] = 255;

						Rgba[Index + 1] = 255;

						Rgba[Index + 2] = 255;
					}
				}
			}
		}
	}

	(Rgba, Size as u32, Size as u32)
}

/// Renders the numeric-count overlay icon.
pub(super) fn Count(Count:i64) -> (Vec<u8>, u32, u32) {
	Render(&Label(Count), false)
}

/// Renders the dot overlay icon used for non-numeric labels.
pub(super) fn Dot() -> (Vec<u8>, u32, u32) { Render("", true) }

#[cfg(test)]
mod Test {
	use super::{Count, Dot, Label};

	#[test]
	fn Label_Clamps_To_99_Plus() {
		assert_eq!(Label(0), "");

		assert_eq!(Label(-3), "");

		assert_eq!(Label(7), "7");

		assert_eq!(Label(99), "99");

		assert_eq!(Label(100), "99+");

		assert_eq!(Label(9999), "99+");
	}

	#[test]
	fn Overlay_Has_32x32_Rgba_And_Red_Centre() {
		let (Rgba, Width, Height) = Count(5);

		assert_eq!((Width, Height), (32, 32));

		assert_eq!(Rgba.len(), 32 * 32 * 4);

		// Top-left corner is outside the disc.
		assert_eq!(Rgba[3], 0);

		// A point near the left edge of the disc is opaque red.
		let Index = ((16 * 32 + 3) * 4) as usize;

		assert_eq!(Rgba[Index + 3], 255);

		assert!(Rgba[Index] > Rgba[Index + 1]);
	}

	#[test]
	fn Different_Counts_Render_Different_Pixels() {
		let (Five, ..) = Count(5);

		let (Seven, ..) = Count(7);

		assert_ne!(Five, Seven);
	}

	#[test]
	fn Large_Counts_Render_99_Plus() {
		let (Ninety_Nine, ..) = Count(99);

		let (Huge, ..) = Count(12345);

		assert_ne!(Ninety_Nine, Huge);

		assert_eq!(Huge, Count(100).0);
	}

	#[test]
	fn Glyphs_Are_White_Pixels_Inside_Disc() {
		let (Rgba, ..) = Count(8);

		let White = Rgba
			.chunks_exact(4)
			.filter(|Pixel| {
				Pixel[0] == 255 && Pixel[1] == 255 && Pixel[2] == 255
			})
			.count();

		assert!(White > 0);
	}

	#[test]
	fn Dot_Is_Red_With_White_Centre() {
		let (Rgba, Width, Height) = Dot();

		assert_eq!((Width, Height), (32, 32));

		let Centre = ((16 * 32 + 16) * 4) as usize;

		assert_eq!(Rgba[Centre..Centre + 4], [255u8, 255, 255, 255]);

		let Edge = ((16 * 32 + 2) * 4) as usize;

		assert_eq!(Rgba[Edge + 3], 255);

		assert_eq!(Rgba[Edge], 204);
	}
}
