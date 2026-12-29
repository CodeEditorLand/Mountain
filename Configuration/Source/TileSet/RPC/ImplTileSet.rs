//! # LibraryMountain::TileSet::RPC::ImplTileSet: RPC layer implementation

#[cfg(feature = "Surface_Generated")]
impl crate::TileSet::Trait::Trait for super::Struct {
	type Row = crate::Generated::RPC::Handler;

	fn rows() -> &'static [Self::Row] { crate::Generated::RPC::HANDLERS }

	fn surface(Row:&Self::Row) -> &'static str { Row.Surface }
}
