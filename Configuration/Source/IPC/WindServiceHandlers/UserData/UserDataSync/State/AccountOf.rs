//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::AccountOf: the current account as the workbench reads it (`null` when none)

/// The current account as the workbench reads it (`null` when none).
pub fn Fn() -> Value {
	let Guard = super::Shared::Fn().lock();

	if Guard.Account.Token.is_empty() {
		Value::Null
	} else {
		json!({
			"authenticationProviderId": Guard.Account.AuthenticationProviderId,
			"token": Guard.Account.Token,
		})
	}
}

use serde_json::{Value, json};
