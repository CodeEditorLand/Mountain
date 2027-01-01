//! # LibraryMountain::Test::RPC_Route_Gate::Support::FixtureLookup::Struct: switchable fixture lookup

/// Fixture lookup with switchable failure modes.
pub struct SupportFixtureLookup {
	pub Resolve_Dispatch: bool,

	pub Resolve_Gap: bool,

	pub Fail_Surface: Option<&'static str>,
}
