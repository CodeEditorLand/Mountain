//! # LibraryMountain::Test::RPC_Route_Gate::Support::FixtureLookup::ImplLookup: fixture resolution port

impl Lookup for Fixture_Lookup {
	fn Resolves_Dispatch(&self, Row:&Dispatch_Row) -> bool {
		self.Resolve_Dispatch && self.Fail_Surface != Some(Row.Surface)
	}

	fn Resolves_Gap(&self, _Row:&Gap) -> bool { self.Resolve_Gap }
}

use LibraryMountain::Generated::RPC::{Dispatch as Dispatch_Row, Gap};
use LibraryMountain::RPC::Gate::Contract::Lookup::Trait as Lookup;

use crate::Support::FixtureLookup::Struct::Struct as Fixture_Lookup;
