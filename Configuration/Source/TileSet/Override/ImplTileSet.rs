//! # LibraryMountain::TileSet::Override::ImplTileSet: Override layer implementation

#[cfg(feature = "Surface_Override")]
impl crate::TileSet::Trait::Trait for super::Struct {
	type Row = crate::Override::Surfaces::Row;

	fn rows() -> &'static [Self::Row] { crate::Override::Surfaces::SURFACES }

	fn surface(Row:&Self::Row) -> &'static str { Row.Surface }
}
