//! # LibraryMountain::Tile::Registry::Known: manual tile membership

/// Whether a manual tile serves `Surface`.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Surface: &str) -> bool { super::Tiles::Const.contains(&Surface) }
