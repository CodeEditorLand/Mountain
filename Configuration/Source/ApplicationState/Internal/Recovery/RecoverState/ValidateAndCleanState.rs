//! # LibraryMountain::ApplicationState::Internal::Recovery::RecoverState::ValidateAndCleanState: filter invalid state entries
//!
//! ## Contract
//!
//! - `Fn(<StateData>, <Validator>) -> ()`: retains only entries whose value
//!   satisfies `<Validator>`, in place.
//! - `MUST` log a warning with the removed and remaining counts when at least
//!   one entry is removed.
//!
//! ## Limits
//!
//! - Does not report which keys were removed or return the removal count.
//! - Does not log when nothing is removed.

/// Retains only the entries of `<StateData>` whose value satisfies
/// `<Validator>`.
pub fn Fn<T>(
	StateData: &mut BBTreeMap<String, T>,

	Validator: impl Fn(&T) -> bool,
) {
	let OriginalLen = StateData.len();

	*StateData = std::mem::take(StateData)
		.into_iter()
		.filter(|(_, Value)| Validator(Value))
		.collect();

	let RemovedCount = OriginalLen - StateData.len();

	if RemovedCount > 0 {
		dev_log!(
			"lifecycle",
			"warn: [RecoverState] Removed {} invalid state entries ({} \
			 remaining)",
			RemovedCount,
			StateData.len()
		);
	}
}

use bbtree::unsync::BBTreeMap;

use crate::dev_log;
