//! # LibraryMountain::TileSet::Manual::ImplTileSet: Manual layer implementation

impl crate::TileSet::Trait::MountainTileSet for super::TileSetManual {
	type Row = &'static str;

	fn rows() -> &'static [Self::Row] {
		#[cfg(feature = "Surface_Generated")]
		{
			&crate::Tile::Registry::Tiles::Const
		}

		#[cfg(not(feature = "Surface_Generated"))]
		{
			&[]
		}
	}

	fn surface(Row: &Self::Row) -> &'static str { *Row }
}
