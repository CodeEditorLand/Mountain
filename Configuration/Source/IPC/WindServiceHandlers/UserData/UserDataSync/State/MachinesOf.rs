//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::MachinesOf: the machine registry as the workbench reads

/// The machine registry as the workbench reads it.
pub fn Fn() -> Value {
	let Guard = super::Shared::Fn().lock();

	json!(
		Guard
			.Machines
			.iter()
			.map(|Machine| {
				json!({
					"id": Machine.Id,
					"isCurrent": Machine.IsCurrent,
					"name": Machine.Name,
				})
			})
			.collect::<Vec<_>>()
	)
}

use serde_json::{Value, json};
