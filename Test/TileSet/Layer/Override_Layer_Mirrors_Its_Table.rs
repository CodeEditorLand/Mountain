//! # LibraryMountain::Test::TileSet::Layer::Override_Layer_Mirrors_Its_Table: Override_Layer_Mirrors_Its_Table

#[cfg(feature = "Surface_Override")]
#[test]
fn Fn() {
	assert_eq!(
		TileSet::Override::TileSetOverride::rows().len(),
		Surface::Projection::Surfaces::Override_Rows().len()
	);

	use LibraryMountain::Override;

	for &Row in Surface::Projection::Surfaces::Override_Rows() {
		let Found = Find::Fn::<TileSet::Override::TileSetOverride>(
			Row.Body.Member.as_str(),
		)
		.expect("override row");

		assert_eq!(Found.Body.Member, Row.Body.Member);

		assert_eq!(Found.Body.Provider, Row.Body.Provider);
	}
}

use LibraryMountain::{
	Generated,
	Tile,
	TileSet::{
		self,
		First,
		Layer,
		Manual,
		Query::Find,
		RPC,
		Trait::MountainTileSet as TileSet_Trait,
	},
};
