//! # LibraryMountain::TileSet::Trait: a layer of surface rows

/// A layer of surface rows addressed by surface id.
pub trait MountainTileSet {
	/// One row in the layer.
	type Row: 'static;

	/// Every row in the layer, in declared order.
	fn rows() -> &'static [Self::Row];

	/// The surface id a row is addressed by.
	fn surface(Row: &Self::Row) -> &str;

	/// The first row whose surface id equals `Surface`.
	fn find(Surface: &str) -> Option<&'static Self::Row> {
		for Row in Self::rows() {
			if Self::surface(Row) == Surface {
				return Some(Row);
			}
		}

		None
	}
}
