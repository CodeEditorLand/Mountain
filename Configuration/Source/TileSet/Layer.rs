//! # LibraryMountain::TileSet::Layer: surface layer enum

/// One surface layer, in dispatch precedence order.
#[cfg(feature = "Surface_Generated")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileSetLayerEnum {
	/// Manual `Source` tiles (`Tile::Registry::Tiles::Const`).
	Manual,

	/// Generated `ExtHostRPC` handler rows and the `ExtHostRPC/` prefix family.
	RPC,

	/// Authored override rows
	/// (`Surface::Projection::Surfaces::Override_Rows()`).
	Override,

	/// Maintain-generated surface rows
	/// (`Surface::Projection::Surfaces::Rows()`).
	Generated,
}
