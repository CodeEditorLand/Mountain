//! # LibraryMountain::Boundary::Scan::Scan_Text: forbidden token scan

/// Line-numbered hits of a forbidden token in code lines.
///
/// `//` comments are not facts and are skipped.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Text: &str) -> Vec<(usize, &'static str)> {
	Common::Boundary::Scan::Scan_Text::Fn(Text)
}
