//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM::TextField: first present string field

/// Returns the first present string field among `Keys`, else `""`.
pub(in super::super) fn Fn(Params:&Value, Keys:&[&str]) -> String {

	for Key in Keys {
		if let Some(Value) = Params.get(*Key) {
			return Value.as_str().unwrap_or("").to_string();
		}
	}

	String::new()
}

use serde_json::Value;
