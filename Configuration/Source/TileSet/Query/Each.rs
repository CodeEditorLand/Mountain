//! # LibraryMountain::TileSet::Query::Each: layer iteration

/// Visits every row of `Set` in declared order.
pub fn Fn<Set: crate::TileSet::Trait::MountainTileSet>(
	mut Visit: impl FnMut(&'static Set::Row),
) {
	for Row in Set::rows() {
		Visit(Row);
	}
}
