//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::UpdateAccount: `userDataSyncAccount:updateAccount`

/// `userDataSyncAccount:updateAccount`.
pub fn Fn(
	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("updateAccount")?;

	let Account = Arguments.first().unwrap_or(&serde_json::Value::Null);

	if Account.is_null() {
		let mut Guard = super::super::State::Shared::Fn().lock();

		Guard.Account = super::super::State::Account::default();

		super::super::State::Persisted::Fn(&Guard)?;

		return Ok(serde_json::Value::Null);
	}

	let Provider = Account
		.get("authenticationProviderId")
		.and_then(serde_json::Value::as_str)
		.ok_or_else(|| {
			String::from("updateAccount expects authenticationProviderId")
		})?;

	let Token = Account
		.get("token")
		.and_then(serde_json::Value::as_str)
		.ok_or_else(|| String::from("updateAccount expects a token"))?;

	let Store = super::super::State::UsableStore::Fn().ok_or_else(|| {
		String::from("updateAccount requires a configured Land sync store")
	})?;

	if !Store.Providers.iter().any(|Id| Id == Provider) {
		return Err(format!(
			"updateAccount rejects authenticationProviderId {Provider}: the store lists no such provider"
		));
	}

	let mut Guard = super::super::State::Shared::Fn().lock();

	Guard.Account = super::super::State::Account {
		AuthenticationProviderId: Provider.to_string(),

		Token: Token.to_string(),
	};

	super::super::State::Persisted::Fn(&Guard)?;

	Ok(serde_json::Value::Null)
}
