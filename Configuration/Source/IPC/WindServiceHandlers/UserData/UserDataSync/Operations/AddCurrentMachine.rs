//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::AddCurrentMachine: `userDataSyncMachines:addCurrentMachine`

/// `userDataSyncMachines:addCurrentMachine`.
pub fn Fn() -> Result<serde_json::Value, String> {
	let _Store = super::super::State::RequireStore::Fn("addCurrentMachine")?;

	let Id = super::super::State::MachineId::Fn();

	let mut Guard = super::super::State::Shared::Fn().lock();

	let Position = Guard.Machines.iter().position(|Machine| Machine.Id == Id);

	if let Some(Position) = Position {
		Guard.Machines[Position].IsCurrent = true;
	} else {
		Guard.Machines.push(super::super::State::Machine {
			Id: Id.clone(),

			IsCurrent: true,

			Name: Id,
		});
	}

	super::super::State::Persisted::Fn(&Guard)?;

	Ok(serde_json::Value::Null)
}
