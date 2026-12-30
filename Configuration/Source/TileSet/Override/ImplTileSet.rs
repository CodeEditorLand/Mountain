//! # LibraryMountain::TileSet::Override::ImplTileSet: Override layer implementation

#[cfg(feature = "Surface_Override")]
impl crate::TileSet::Trait::Trait for super::Struct {
	type Row = crate::Surface::Projection::Surfaces::Row;

	fn rows() -> &'static [Self::Row] { crate::Surface::Projection::Surfaces::Override_Rows() }

	fn surface(Row:&Self::Row) -> &'static str { Row.Surface }
}
