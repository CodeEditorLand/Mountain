//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::MachineId: the machine id for this installation (the current registration id)

/// The machine id for this installation (the current registration id).
pub fn Fn() -> String {
	let Guard = super::Shared::Fn().lock();

	if let Some(Current) =
		Guard.Machines.iter().find(|Machine| Machine.IsCurrent)
	{
		return Current.Id.clone();
	}

	drop(Guard);

	format!("machine-{:x}", std::process::id())
}
