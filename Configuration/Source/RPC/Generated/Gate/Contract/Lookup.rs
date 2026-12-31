//! # LibraryMountain::RPC::Generated::Gate::Contract::Lookup: resolution port
//!
//! ## Contract
//!
//! - `Trait`: resolution port over a generated table set so tests can prove
//!   failure modes; `Resolves_Dispatch` and `Resolves_Gap` report whether one
//!   generated row resolves through every lookup path.
//!
//! ## Limits
//!
//! - Does not read files or tables itself; the implementation owns resolution.

use crate::Generated::RPC::{Dispatch as Dispatch_Row, Gap};

/// Resolution port used by `Evaluate` so tests can prove failure modes.
pub trait ContractLookup {
	/// Whether `Row` resolves through every generated dispatch lookup path.
	fn Resolves_Dispatch(&self, Row:&Dispatch_Row) -> bool;

	/// Whether `Row` resolves as an explicit gap through every gap lookup path.
	fn Resolves_Gap(&self, Row:&Gap) -> bool;
}
