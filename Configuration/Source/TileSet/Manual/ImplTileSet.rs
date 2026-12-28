//! # LibraryMountain::TileSet::Manual::ImplTileSet: Manual layer implementation

impl crate::TileSet::Trait::Trait for super::Struct {

	type Row = &'static str;

	fn rows() -> &'static [Self::Row] {
		#[cfg(feature = "Water_Generated")]
		{
			&crate::Tile::Registry::Tiles::Const
		}

		#[cfg(not(feature = "Water_Generated"))]
		{
			&[]
		}
	}

	fn surface(Row:&Self::Row) -> &'static str { *Row }
}
