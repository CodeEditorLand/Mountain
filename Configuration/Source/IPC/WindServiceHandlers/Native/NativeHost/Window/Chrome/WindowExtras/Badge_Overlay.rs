//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Badge_Overlay: taskbar overlay badge icon
//!
//! ## Contract
//!
//! - `Count(Count) -> (RGBA, Width, Height)`: renders a 32x32 RGBA taskbar
//!   overlay icon: a red disc with the decimal count in white; counts above
//!   `99` render as `"99+"` and counts `<= 0` render the plain disc.
//! - `Dot() -> (RGBA, Width, Height)`: renders a 32x32 RGBA red disc with a
//!   white centre dot, used for non-numeric badge labels.
//! - `Text(Text) -> (RGBA, Width, Height)`: renders a 32x32 RGBA red disc with
//!   `Text` in white when every character has a glyph in the built-in 3x5
//!   bitmap font; an empty string or any unsupported character falls back to
//!   the white centre dot (`Dot`).
//! - Pixels are row-major RGBA (`[r, g, b, a]`), alpha-antialiased at the disc
//!   edge; pixels outside the disc are fully transparent. Glyph pixels are
//!   clipped to the opaque disc so long labels never paint outside it.
//!
//! ## Limits
//!
//! - The built-in 3x5 bitmap font covers digits, ASCII letters (lowercase is
//!   drawn as uppercase) and the symbols `+ - ! ? . : # % * / \ _` plus space;
//!   other characters fall back to the dot.
//! - Labels are capped at 8 glyphs and shrink from 4x to 2x to 1x scale as the
//!   glyph count grows; text is not wrapped.
//! - Purely a pixel generator; `Set_Application_Badge` owns handing the image
//!   to the taskbar.

/// One 3x5 glyph row mask (bit 2 = leftmost column).
fn Glyph(Character: char) -> Option<[[u8; 3]; 5]> {
	let Character = if Character.is_ascii_lowercase() {
		Character.to_ascii_uppercase()
	} else {
		Character
	};

	let Rows: [[u8; 3]; 5] = match Character {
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

		'A' => [[1, 1, 1], [1, 0, 1], [1, 1, 1], [1, 0, 1], [1, 0, 1]],

		'B' => [[1, 1, 0], [1, 0, 1], [1, 1, 0], [1, 0, 1], [1, 1, 0]],

		'C' => [[1, 1, 1], [1, 0, 0], [1, 0, 0], [1, 0, 0], [1, 1, 1]],

		'D' => [[1, 1, 0], [1, 0, 1], [1, 0, 1], [1, 0, 1], [1, 1, 0]],

		'E' => [[1, 1, 1], [1, 0, 0], [1, 1, 0], [1, 0, 0], [1, 1, 1]],

		'F' => [[1, 1, 1], [1, 0, 0], [1, 1, 0], [1, 0, 0], [1, 0, 0]],

		'G' => [[1, 1, 1], [1, 0, 0], [1, 0, 1], [1, 0, 1], [1, 1, 1]],

		'H' => [[1, 0, 1], [1, 0, 1], [1, 1, 1], [1, 0, 1], [1, 0, 1]],

		'I' => [[1, 1, 1], [0, 1, 0], [0, 1, 0], [0, 1, 0], [1, 1, 1]],

		'J' => [[0, 0, 1], [0, 0, 1], [0, 0, 1], [1, 0, 1], [1, 1, 1]],

		'K' => [[1, 0, 1], [1, 0, 1], [1, 1, 0], [1, 0, 1], [1, 0, 1]],

		'L' => [[1, 0, 0], [1, 0, 0], [1, 0, 0], [1, 0, 0], [1, 1, 1]],

		'M' => [[1, 0, 1], [1, 1, 1], [1, 1, 1], [1, 0, 1], [1, 0, 1]],

		'N' => [[1, 0, 1], [1, 1, 1], [1, 1, 1], [1, 1, 1], [1, 0, 1]],

		'O' => [[1, 1, 1], [1, 0, 1], [1, 0, 1], [1, 0, 1], [1, 1, 1]],

		'P' => [[1, 1, 1], [1, 0, 1], [1, 1, 1], [1, 0, 0], [1, 0, 0]],

		'Q' => [[1, 1, 1], [1, 0, 1], [1, 0, 1], [1, 1, 1], [0, 0, 1]],

		'R' => [[1, 1, 1], [1, 0, 1], [1, 1, 0], [1, 0, 1], [1, 0, 1]],

		'S' => [[1, 1, 1], [1, 0, 0], [1, 1, 1], [0, 0, 1], [1, 1, 1]],

		'T' => [[1, 1, 1], [0, 1, 0], [0, 1, 0], [0, 1, 0], [0, 1, 0]],

		'U' => [[1, 0, 1], [1, 0, 1], [1, 0, 1], [1, 0, 1], [1, 1, 1]],

		'V' => [[1, 0, 1], [1, 0, 1], [1, 0, 1], [1, 0, 1], [0, 1, 0]],

		'W' => [[1, 0, 1], [1, 0, 1], [1, 1, 1], [1, 1, 1], [1, 0, 1]],

		'X' => [[1, 0, 1], [1, 0, 1], [0, 1, 0], [1, 0, 1], [1, 0, 1]],

		'Y' => [[1, 0, 1], [1, 0, 1], [0, 1, 0], [0, 1, 0], [0, 1, 0]],

		'Z' => [[1, 1, 1], [0, 0, 1], [0, 1, 0], [1, 0, 0], [1, 1, 1]],

		'!' => [[0, 1, 0], [0, 1, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]],

		'?' => [[1, 1, 1], [0, 0, 1], [0, 1, 1], [0, 0, 0], [0, 1, 0]],

		'.' => [[0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 1, 0]],

		':' => [[0, 0, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0], [0, 0, 0]],

		'#' => [[1, 0, 1], [1, 1, 1], [1, 0, 1], [1, 1, 1], [1, 0, 1]],

		'%' => [[1, 0, 1], [0, 0, 1], [0, 1, 0], [1, 0, 0], [1, 0, 1]],

		'*' => [[0, 0, 0], [1, 0, 1], [0, 1, 0], [1, 0, 1], [0, 0, 0]],

		'/' => [[0, 0, 1], [0, 0, 1], [0, 1, 0], [1, 0, 0], [1, 0, 0]],

		'\\' => [[1, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, 1]],

		'_' => [[0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [1, 1, 1]],

		' ' => [[0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0]],

		_ => return None,
	};

	Some(Rows)
}

/// The label rendered for a numeric count (`99+` above two digits).
fn Label(Count: i64) -> String {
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
fn Render(Text: &str, Dot: bool) -> (Vec<u8>, u32, u32) {
	const Size: i32 = 32;

	let Center = (Size as f32 - 1.0) / 2.0;

	let Radius = 15.0f32;

	let mut RGBA = vec![0u8; (Size * Size * 4) as usize];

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

			RGBA[Index] = 204;

			RGBA[Index + 1] = 32;

			RGBA[Index + 2] = 32;

			RGBA[Index + 3] = Alpha;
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

					RGBA[Index] = 255;

					RGBA[Index + 1] = 255;

					RGBA[Index + 2] = 255;
				}
			}
		}

		return (RGBA, Size as u32, Size as u32);
	}

	let Glyphs: Vec<[[u8; 3]; 5]> =
		Text.chars().filter_map(Glyph).take(8).collect();

	if Glyphs.is_empty() {
		return (RGBA, Size as u32, Size as u32);
	}

	let Scale: i32 = if Glyphs.len() <= 2 {
		4
	} else if Glyphs.len() <= 4 {
		2
	} else {
		1
	};

	let Glyph_Width = 3 * Scale;

	let Glyph_Height = 5 * Scale;

	let Gap = Scale;

	let Origin_X = (Size
		- (Glyphs.len() as i32 * Glyph_Width
			+ (Glyphs.len() as i32 - 1) * Gap))
		/ 2;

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

						// Keep glyphs inside the opaque disc.
						if RGBA[Index + 3] == 0 {
							continue;
						}

						RGBA[Index] = 255;

						RGBA[Index + 1] = 255;

						RGBA[Index + 2] = 255;
					}
				}
			}
		}
	}

	(RGBA, Size as u32, Size as u32)
}

/// Renders the numeric-count overlay icon.
pub(super) fn Count(Count: i64) -> (Vec<u8>, u32, u32) {
	Render(&Label(Count), false)
}

/// Renders the dot overlay icon used for non-numeric labels.
pub(super) fn Dot() -> (Vec<u8>, u32, u32) { Render("", true) }

/// Renders `Text` in the built-in pixel font, falling back to the dot when the
/// label is empty or contains a character without a glyph.
pub(super) fn Text(Text: &str) -> (Vec<u8>, u32, u32) {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() || !Trimmed.chars().all(|C| Glyph(C).is_some()) {
		return Render("", true);
	}

	Render(Trimmed, false)
}

#[cfg(test)]
mod Test {
	use super::{Count, Dot, Label, Text};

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
	fn Overlay_Has_32x32_RGBA_And_Red_Centre() {
		let (RGBA, Width, Height) = Count(5);

		assert_eq!((Width, Height), (32, 32));

		assert_eq!(RGBA.len(), 32 * 32 * 4);

		// Top-left corner is outside the disc.
		assert_eq!(RGBA[3], 0);

		// A point near the left edge of the disc is opaque red.
		let Index = ((16 * 32 + 3) * 4) as usize;

		assert_eq!(RGBA[Index + 3], 255);

		assert!(RGBA[Index] > RGBA[Index + 1]);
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
		let (RGBA, ..) = Count(8);

		assert!(
			RGBA.chunks_exact(4)
				.filter(|Pixel| {
					Pixel[0] == 255 && Pixel[1] == 255 && Pixel[2] == 255
				})
				.count()
				> 0
		);
	}

	#[test]
	fn Dot_Is_Red_With_White_Centre() {
		let (RGBA, Width, Height) = Dot();

		assert_eq!((Width, Height), (32, 32));

		let Centre = ((16 * 32 + 16) * 4) as usize;

		assert_eq!(RGBA[Centre..Centre + 4], [255u8, 255, 255, 255]);

		let Edge = ((16 * 32 + 2) * 4) as usize;

		// The disc edge is opaque red: red dominates both other channels.
		assert_eq!(RGBA[Edge + 3], 255);

		assert!(RGBA[Edge] > RGBA[Edge + 1]);

		assert!(RGBA[Edge] > RGBA[Edge + 2]);

		// Corners outside the disc stay fully transparent.
		assert_eq!(RGBA[3], 0);

		assert_eq!(RGBA[(31 * 4) + 3], 0);
	}

	#[test]
	fn Text_Renders_Letters_And_Symbols_Inside_32x32_RGBA() {
		for Sample in ["Hi", "OK", "A", "?", "3!", "Build", "PR#42"] {
			let (RGBA, Width, Height) = Text(Sample);

			assert_eq!((Width, Height), (32, 32));

			assert_eq!(RGBA.len(), 32 * 32 * 4);

			assert!(
				RGBA.chunks_exact(4)
					.filter(|Pixel| {
						Pixel[0] == 255 && Pixel[1] == 255 && Pixel[2] == 255
					})
					.count()
					> 0,
				"sample {Sample} drew no glyph pixels"
			);

			assert_ne!(RGBA, Dot().0, "sample {Sample} fell back to the dot");
		}
	}

	#[test]
	fn Lowercase_Matches_Uppercase() {
		assert_eq!(Text("ok").0, Text("OK").0);

		assert_eq!(Text("Land").0, Text("LAND").0);
	}

	#[test]
	fn Unsupported_Or_Empty_Text_Falls_Back_To_Dot() {
		assert_eq!(Text("").0, Dot().0);

		assert_eq!(Text("   ").0, Dot().0);

		assert_eq!(Text("hello\u{263A}").0, Dot().0);

		assert_eq!(Text("a\u{00E9}b").0, Dot().0);
	}

	#[test]
	fn Long_Labels_Stay_Inside_The_Disc() {
		let (RGBA, Width, Height) = Text("ABCDEFGH");

		assert_eq!((Width, Height), (32, 32));

		for Y in 0..32i32 {
			for X in 0..32i32 {
				let Index = ((Y * 32 + X) * 4) as usize;

				if RGBA[Index] == 255
					&& RGBA[Index + 1] == 255
					&& RGBA[Index + 2] == 255
				{
					let Dx = X as f32 - 15.5;

					let Dy = Y as f32 - 15.5;

					assert!(
						(Dx * Dx + Dy * Dy).sqrt() <= 15.5,
						"glyph pixel at ({X}, {Y}) lies outside the disc"
					);
				}
			}
		}
	}
}
