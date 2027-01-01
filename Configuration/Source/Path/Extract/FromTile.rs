//! # LibraryMountain::Path::Extract::FromTile: surface from tile id

/// Surface id from a tile id; `None` unless it starts with `Mountain/`.
pub fn Fn(Tile: &str) -> Option<&str> {
	Common::Surface::Path::Extract::FromTile::Fn("Mountain", Tile)
}
