//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::ManualSync::Dispatch: routes one `userDataSync:manualSync/*` command

/// Routes one `userDataSync:manualSync/*` command.
pub fn Fn(
	Command: &str,

	Arguments: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
	let Name = Command.trim_start_matches("userDataSync:manualSync/");

	let Id =
		Arguments.first().and_then(serde_json::Value::as_str).unwrap_or("");

	match Name {
		"merge" => {
			let _Store = super::super::State::RequireStore::Fn(Command)?;

			super::Merge::Fn(Id)
		},

		"apply" => super::Apply::Fn(Id),

		"stop" => {
			let _Store = super::super::State::RequireStore::Fn(Command)?;

			super::Stop::Fn(Id)
		},

		"dispose" => {
			let _Store = super::super::State::RequireStore::Fn(Command)?;

			super::Dispose::Fn(Id)
		},

		_ => Err(format!("manualSync: unknown command {Name}")),
	}
}
