//! # LibraryMountain::Test::TileSet::Layer::Generated_And_RPC_Layers_Mirror_Their_Tables: Generated_And_RPC_Layers_Mirror_Their_Tables

#[test]
fn Fn() {
	assert_eq!(
		TileSet::Generated::Struct::rows().len(),
		Surface::Projection::Surfaces::Rows().len()
	);

	for Row in Surface::Projection::Surfaces::Rows() {
		let Found = Find::Fn::<TileSet::Generated::Struct>(Row.Surface)
			.expect("generated row");

		assert_eq!(Found.Surface, Row.Surface);

		assert_eq!(Found.Tile, Row.Tile);

		assert_eq!(Found.Provider, Row.Provider);
	}

	assert_eq!(RPC::Struct::rows().len(), Generated::RPC::HANDLERS.len());

	for Row in Generated::RPC::HANDLERS {
		let Found = Find::Fn::<RPC::Struct>(Row.Surface).expect("rpc row");

		assert_eq!(Found.Surface, Row.Surface);

		assert_eq!(Found.Shape, Row.Shape);

		assert_eq!(Found.Provider, Row.Provider);
	}

	assert!(Find::Fn::<RPC::Struct>("ExtHostRPC/NotAShape").is_none());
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
