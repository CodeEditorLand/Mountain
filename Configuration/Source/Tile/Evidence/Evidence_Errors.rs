//! # LibraryMountain::Tile::Evidence::Evidence_Errors: evidence tree check

/// Checks every manual tile and family `EVIDENCE` row against the source tree.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(MountainRoot:&std::path::Path) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for Surface in crate::Tile::Registry::Tiles::Const {
		super::Check_Rows::Fn(
			Surface,

			super::Evidence_Of::Fn(Surface),

			MountainRoot,

			&mut Out,
		);
	}

	for (Index, Rows) in super::Family_Evidence::Fn().iter().enumerate() {
		super::Check_Rows::Fn(
			if Index == 0 { "RPC::Family" } else { "Relay" },

			Rows,

			MountainRoot,

			&mut Out,
		);
	}

	Out
}
