//! # LibraryMountain::Test::TileSet::Layer::Generated_And_RPC_Layers_Mirror_Their_Tables: Generated_And_RPC_Layers_Mirror_Their_Tables

#[test]
fn Fn() {
	assert_eq!(
		TileSet::Generated::TileSetGenerated::rows().len(),
		Surface::Projection::Surfaces::Rows().len()
	);

	for &Row in Surface::Projection::Surfaces::Rows() {
		let Found = Find::Fn::<TileSet::Generated::TileSetGenerated>(
			Row.Body.Member.as_str(),
		)
		.expect("generated row");

		assert_eq!(Found.Body.Member, Row.Body.Member);

		assert_eq!(Found.Body.Tile, Row.Body.Tile);

		assert_eq!(Found.Body.Provider, Row.Body.Provider);
	}

	assert_eq!(RPC::TileSetRPC::rows().len(), Generated::RPC::HANDLERS.len());

	for Row in Generated::RPC::HANDLERS {
		let Found = Find::Fn::<RPC::TileSetRPC>(Row.Surface).expect("rpc row");

		assert_eq!(Found.Surface, Row.Surface);

		assert_eq!(Found.Shape, Row.Shape);

		assert_eq!(Found.Provider, Row.Provider);
	}

	assert!(Find::Fn::<RPC::TileSetRPC>("ExtHostRPC/NotAShape").is_none());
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
