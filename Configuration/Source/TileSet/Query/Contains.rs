//! # LibraryMountain::TileSet::Query::Contains: layer membership

/// Whether `Set` has a row for `Surface`.
pub fn Fn<Set: crate::TileSet::Trait::MountainTileSet>(Surface: &str) -> bool {
	Set::find(Surface).is_some()
}
