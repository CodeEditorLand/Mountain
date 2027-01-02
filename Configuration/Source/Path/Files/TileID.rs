//! # LibraryMountain::Path::Files::TileID: tile id for `Surface`: `Mountain/<Surface>`

/// Tile id for `Surface`: `Mountain/<Surface>`.
pub fn Fn(Surface: &str) -> String {
	Common::Surface::Path::Build::TileID::Fn("Mountain", Surface)
}
