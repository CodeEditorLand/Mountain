//! # LibraryMountain::TileSet::Override::ImplTileSet: Override layer implementation

#[cfg(feature = "Surface_Override")]
impl crate::TileSet::Trait::MountainTileSet for super::TileSetOverride {
	type Row = &'static Common::Notice::SurfaceDescriptor;

	fn rows() -> &'static [Self::Row] {
		crate::Surface::Projection::Surfaces::Override_Rows()
	}

	fn surface(Row: &Self::Row) -> &str { Row.Body.Member.as_str() }
}
