//! # LibraryMountain::Binary::Host::Tray::SwitchTrayIcon::Tint: theme-aware tray silhouette
//!
//! ## Contract
//!
//! - `Fn(RGBA, IsDarkMode) -> Vec<u8>`: converts one row-major RGBA icon into a
//!   monochrome silhouette that contrasts with the taskbar theme: dark mode
//!   paints every pixel white, light mode paints it near-black; each pixel's
//!   alpha is preserved unchanged and the byte length is identical.
//! - `Optional(RGBA, IsDarkMode, PreserveColors) -> Vec<u8>`: returns `RGBA`
//!   unchanged (original colours and alpha preserved) when `PreserveColors` is
//!   true; otherwise identical to `Fn`.
//!
//! ## Limits
//!
//! - `Fn` loses the original icon colours (a silhouette, not a recolour);
//!   callers opt out with `Optional(..., true)` / `preserveColors: true`.
//! - Does not alter the icon's dimensions.

/// Returns the theme-tinted RGBA bytes for one icon.
pub(super) fn Fn(RGBA: &[u8], Is_Dark_Mode: bool) -> Vec<u8> {
	let (Red, Green, Blue) =
		if Is_Dark_Mode { (255u8, 255u8, 255u8) } else { (20u8, 20u8, 20u8) };

	let mut Tinted = Vec::with_capacity(RGBA.len());

	for Pixel in RGBA.chunks_exact(4) {
		Tinted.push(Red);

		Tinted.push(Green);

		Tinted.push(Blue);

		Tinted.push(Pixel[3]);
	}

	Tinted
}

/// Returns `RGBA` unchanged when `Preserve_Colors` is true, otherwise the
/// theme-tinted silhouette from `Fn`.
pub(super) fn Optional(
	RGBA: &[u8],

	Is_Dark_Mode: bool,

	Preserve_Colors: bool,
) -> Vec<u8> {
	if Preserve_Colors { RGBA.to_vec() } else { Fn(RGBA, Is_Dark_Mode) }
}

#[cfg(test)]
mod Test {
	use super::{Fn as Tint, Optional};

	const Source: [u8; 12] = [10, 20, 30, 255, 40, 50, 60, 0, 70, 80, 90, 128];

	/// Tinting preserves the pixel count and every alpha channel; dark mode
	/// renders every opaque colour as white and light mode as a uniform
	/// near-black.
	#[test]
	fn Dark_Mode_Is_White_And_Preserves_Alpha() {
		let Tinted = Tint(&Source, true);

		assert_eq!(Tinted.len(), Source.len());

		for (Input, Output) in
			Source.chunks_exact(4).zip(Tinted.chunks_exact(4))
		{
			assert_eq!(Output[3], Input[3], "alpha must be preserved");

			assert_eq!(&Output[0..3], &[255u8, 255, 255]);
		}
	}

	#[test]
	fn Light_Mode_Is_Near_Black_And_Preserves_Alpha() {
		let Tinted = Tint(&Source, false);

		assert_eq!(Tinted.len(), Source.len());

		for (Input, Output) in
			Source.chunks_exact(4).zip(Tinted.chunks_exact(4))
		{
			assert_eq!(Output[3], Input[3]);

			assert_eq!(Output[0], Output[1]);

			assert_eq!(Output[1], Output[2]);

			assert!(Output[0] < 255, "light mode must not be white");
		}
	}

	/// Preserving colours is the identity; disabling preservation applies the
	/// mode tint; the choice is total over both flags.
	#[test]
	fn Preserve_Colors_Returns_The_Original_Bytes() {
		assert_eq!(Optional(&Source, true, true), Source);

		assert_eq!(Optional(&Source, false, true), Source);

		assert_eq!(Optional(&Source, true, false), Tint(&Source, true));

		assert_eq!(Optional(&Source, false, false), Tint(&Source, false));

		assert_ne!(
			Optional(&Source, true, false),
			Optional(&Source, false, false)
		);
	}
}
