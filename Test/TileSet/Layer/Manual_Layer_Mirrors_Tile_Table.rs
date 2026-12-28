//! # LibraryMountain::Test::TileSet::Layer::Manual_Layer_Mirrors_Tile_Table: Manual_Layer_Mirrors_Tile_Table

#[test]
fn Fn() {

	assert_eq!(
		Manual::Struct::rows().len(),

		Tile::Registry::Tiles::Const.len()
	);

	for (Layer_Row, Tile_Surface) in
		Manual::Struct::rows().iter().zip(Tile::Registry::Tiles::Const.iter())

	{
		assert_eq!(*Layer_Row, *Tile_Surface);
	}

	for Surface in Tile::Registry::Tiles::Const {
		assert_eq!(
			Manual::Struct::surface(
				Manual::Struct::find(Surface).expect("manual row")
			),

			Surface
		);

		assert!(TileSet::Query::Contains::Fn::<Manual::Struct>(Surface));
	}

	assert!(Manual::Struct::find("VSCodeAPI/unknown/x").is_none());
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
