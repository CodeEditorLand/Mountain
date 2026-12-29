//! # LibraryMountain::Test::TileSet::Layer::Override_Layer_Mirrors_Its_Table: Override_Layer_Mirrors_Its_Table

#[cfg(feature = "Surface_Override")]
#[test]
fn Fn() {
	assert_eq!(
		TileSet::Override::Struct::rows().len(),
		Override::Surfaces::SURFACES.len()
	);

	use LibraryMountain::Override;

	for Row in Override::Surfaces::SURFACES {
		let Found = Find::Fn::<TileSet::Override::Struct>(Row.Surface)
			.expect("override row");

		assert_eq!(Found.Surface, Row.Surface);

		assert_eq!(Found.Provider, Row.Provider);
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
		Trait::Trait as TileSet_Trait,
	},
};
