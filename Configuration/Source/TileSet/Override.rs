//! # LibraryMountain::TileSet::Override: the authored override layer

/// The authored `Surface::Projection::Surfaces::Override_Rows()` layer.
#[cfg(feature = "Surface_Override")]
pub struct TileSetOverride;

#[cfg(feature = "Surface_Override")]
pub mod ImplTileSet;
