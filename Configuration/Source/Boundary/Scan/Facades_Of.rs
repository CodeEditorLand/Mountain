//! # LibraryMountain::Boundary::Scan::Facades_Of: cross-plane pub use facade scan

/// Cross-plane `pub use` facade lines found in product source, line-numbered.
///
/// Delegated to `Common::Boundary::Scan::Facades_Of::Fn`: only a leading `::`
/// or an external crate root is a facade; local barrel re-exports are allowed.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Text:&str) -> Vec<(usize, String)> {

	Common::Boundary::Scan::Facades_Of::Fn(Text)
}
