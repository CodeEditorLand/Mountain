//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::AutoSyncTurnOff: `userDataAutoSync:turnOff`

/// `userDataAutoSync:turnOff`.
pub fn Fn(
	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	let Everywhere =
		Arguments.first().and_then(serde_json::Value::as_bool).unwrap_or(false);

	if super::super::State::UsableStore::Fn().is_none() {
		return Ok(serde_json::Value::Null);
	}

	let HasAccount = {
		let Guard = super::super::State::Shared::Fn().lock();

		!Guard.Account.Token.is_empty()
	};

	if HasAccount {
		let mut Guard = super::super::State::Shared::Fn().lock();

		Guard.Machines.retain(|Machine| !Machine.IsCurrent);

		super::super::State::Persisted::Fn(&Guard)?;
	}

	if Everywhere {
		let _ = super::ResetRemote::Fn()?;
	} else {
		let _ = super::ResetLocal::Fn()?;
	}

	let mut Guard = super::super::State::Shared::Fn().lock();

	Guard.AutoSyncEnabled = false;

	super::super::State::Persisted::Fn(&Guard)?;

	Ok(serde_json::Value::Null)
}
