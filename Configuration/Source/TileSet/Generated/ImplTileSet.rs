//! # LibraryMountain::TileSet::Generated::ImplTileSet: Generated layer implementation

#[cfg(feature = "Surface_Generated")]
impl crate::TileSet::Trait::Trait for super::Struct {
	type Row = crate::Generated::Index::Surfaces::Row;

	fn rows() -> &'static [Self::Row] {
		crate::Generated::Index::Surfaces::SURFACES
	}

	fn surface(Row:&Self::Row) -> &'static str { Row.Surface }
}
