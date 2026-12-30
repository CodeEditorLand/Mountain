//! # LibraryMountain::TileSet::Layer: surface layer enum

/// One surface layer, in dispatch precedence order.
#[cfg(feature = "Surface_Generated")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// Manual `Source` tiles (`Tile::Registry::Tiles::Const`).
	Manual,

	/// Generated `ExtHostRPC` handler rows and the `ExtHostRPC/` prefix family.
	RPC,

	/// Authored override rows (`Override::Surfaces::SURFACES`).
	Override,

	/// Maintain-generated surface rows
	/// (`Generated::Index::Surfaces::SURFACES`).
	Generated,
}
