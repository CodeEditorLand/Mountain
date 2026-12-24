//! # LibraryMountain::Tile::Evidence::Family_Evidence: family tile evidence rows

/// The family tiles' borrowed evidence rows (`RPC::Family`, `Relay`).
#[cfg(feature = "Water_Generated")]
pub fn Fn() -> [&'static [&'static str]; 2] {
	[&crate::RPC::Family::EVIDENCE, &crate::Relay::Evidence::Const]
}
