//! # LibraryMountain::RPC::Generated::Gate::Contract::Summary::Detail: one-line gate detail

use super::Struct;

impl Struct {
	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"dispatch {}/{} resolved (unresolved {}); gaps {}/{} explicit \
			 (missing {}); passthrough {}/{} classified (unclassified {}); \
			 silent {}",
			self.Dispatch_Resolved,
			self.Dispatch_Total,
			self.Dispatch_Unresolved.len(),
			self.Gap_Total,
			self.Gap_Expected,
			self.Gap_Missing.len(),
			self.Passthrough_Classified,
			self.Passthrough_Total,
			self.Passthrough_Unclassified.len(),
			self.Silent,
		)
	}
}
