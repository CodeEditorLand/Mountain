//! # LibraryMountain::RPC::Generated::Gate::Contract::Summary::Passed: gate pass predicate

use super::ContractSummaryRow;

impl ContractSummaryRow {
	/// Whether every route-gate condition holds.
	pub fn Passed(&self) -> bool {
		self.Dispatch_Total > 0
			&& self.Dispatch_Total == self.Dispatch_Resolved
			&& self.Dispatch_Unresolved.is_empty()
			&& self.Gap_Total == self.Gap_Expected
			&& self.Gap_Missing.is_empty()
			&& self.Silent == 0
	}
}
