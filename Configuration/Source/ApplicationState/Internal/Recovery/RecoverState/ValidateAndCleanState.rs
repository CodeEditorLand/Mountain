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

use std::collections::HashMap;

use crate::dev_log;

/// Retains only the entries of `<StateData>` whose value satisfies
/// `<Validator>`.
pub fn Fn<T>(StateData:&mut HashMap<String, T>, Validator:impl Fn(&T) -> bool) {

	let OriginalLen = StateData.len();

	StateData.retain(|_, Value| Validator(Value));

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
