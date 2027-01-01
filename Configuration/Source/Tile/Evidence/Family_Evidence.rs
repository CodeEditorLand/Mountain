//! # LibraryMountain::Tile::Evidence::Family_Evidence: family tile evidence rows

/// The family tiles' borrowed evidence rows (`RPC::Family`, `Relay`).
#[cfg(feature = "Surface_Generated")]
pub fn Fn() -> [&'static [&'static str]; 2] {

	[
		&crate::RPC::Generated::Family::EVIDENCE::Const,

		&crate::Relay::Evidence::Const,
	]
}
