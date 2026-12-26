//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM::OptionalNumberField: first present numeric field

/// Returns the first present numeric field among `Keys`, else `None`.
pub(in super::super) fn Fn(Params:&Value, Keys:&[&str]) -> Option<u64> {

	for Key in Keys {
		if let Some(Value) = Params.get(*Key) {
			return Value.as_u64();
		}
	}

	None
}

use serde_json::Value;
