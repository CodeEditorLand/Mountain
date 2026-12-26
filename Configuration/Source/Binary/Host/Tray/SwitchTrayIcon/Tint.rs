//! # LibraryMountain::Binary::Host::Tray::SwitchTrayIcon::Tint: theme-aware tray silhouette
//!
//! ## Contract
//!
//! - `Fn(Rgba, IsDarkMode) -> Vec<u8>`: converts one row-major RGBA icon into a
//!   monochrome silhouette that contrasts with the taskbar theme: dark mode
//!   paints every pixel white, light mode paints it near-black; each pixel's
//!   alpha is preserved unchanged and the byte length is identical.
//!
//! ## Limits
//!
//! - Loses the original icon colours (a silhouette, not a recolour).
//! - Does not alter the icon's dimensions.

/// Returns the theme-tinted RGBA bytes for one icon.
pub(super) fn Fn(Rgba:&[u8], Is_Dark_Mode:bool) -> Vec<u8> {
	let (Red, Green, Blue) =
		if Is_Dark_Mode { (255u8, 255u8, 255u8) } else { (20u8, 20u8, 20u8) };

	let mut Tinted = Vec::with_capacity(Rgba.len());

	for Pixel in Rgba.chunks_exact(4) {
		Tinted.push(Red);

		Tinted.push(Green);

		Tinted.push(Blue);

		Tinted.push(Pixel[3]);
	}

	Tinted
}

#[cfg(test)]
mod Test {
	use super::Fn as Tint;

	#[test]
	fn Dark_Mode_Is_White_And_Preserves_Alpha() {
		let Source = vec![10u8, 20, 30, 255, 40, 50, 60, 0, 70, 80, 90, 128];

		let Tinted = Tint(&Source, true);

		assert_eq!(Tinted.len(), Source.len());

		assert_eq!(Tinted[0..4], [255u8, 255, 255, 255]);

		assert_eq!(Tinted[4..8], [255u8, 255, 255, 0]);

		assert_eq!(Tinted[8..12], [255u8, 255, 255, 128]);
	}

	#[test]
	fn Light_Mode_Is_Near_Black_And_Preserves_Alpha() {
		let Source = vec![10u8, 20, 30, 200];

		let Tinted = Tint(&Source, false);

		assert_eq!(Tinted, vec![20, 20, 20, 200]);
	}
}
