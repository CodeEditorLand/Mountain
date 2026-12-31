//! # LibraryMountain::TileSet::Generated::ImplTileSet: Generated layer implementation

#[cfg(feature = "Surface_Generated")]
impl crate::TileSet::Trait::MountainTileSet for super::TileSetGenerated {
	type Row = &'static Common::Notice::SurfaceDescriptor;

	fn rows() -> &'static [Self::Row] {
		crate::Surface::Projection::Surfaces::Rows()
	}

	fn surface(Row:&Self::Row) -> &str { Row.Body.Member.as_str() }
}
