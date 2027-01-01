//! # LibraryMountain::TileSet::Query::Find: layer lookup

/// The row of `Set` serving `Surface`, or `None`.
pub fn Fn<Set: crate::TileSet::Trait::MountainTileSet>(
	Surface: &str,
) -> Option<&'static Set::Row> {
	Set::find(Surface)
}
