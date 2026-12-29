//! # LibraryMountain::Boundary::Scan::Facades_Of: pub use facade scan

/// `pub use` facade lines found in product source, line-numbered.
///
/// Borrowed rule from `Maintain::Boundary`: a `pub use` line is a facade and
/// must not exist under `Configuration/Source`.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Text:&str) -> Vec<(usize, String)> {
	Common::Boundary::Scan::Facades_Of::Fn(Text)
}
