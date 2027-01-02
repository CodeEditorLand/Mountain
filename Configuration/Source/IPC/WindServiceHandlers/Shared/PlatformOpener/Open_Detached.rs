//! # LibraryMountain::IPC::WindServiceHandlers::Shared::PlatformOpener::Open_Detached::Fn: Open_Detached

/// Spawns the platform opener for `URI` through
/// `Hosted::Process::Spawn::Detached` without waiting for exit status; a spawn
/// failure is reported synchronously.
pub fn Fn(URI: &str) -> Result<(), String> {
	let Started = if Hosted::Platform::Is_MacOS::Const {
		Hosted::Process::Spawn::Detached(
			&Hosted::Process::Specification::Specification::New("open")
				.With_Arguments([URI])
				.With_Stdin(Hosted::Process::Stdin::Stdin::Inherit)
				.With_Stdout(Hosted::Process::Output::Output::Inherit)
				.With_Stderr(Hosted::Process::Output::Output::Inherit),
		)
	} else if Hosted::Platform::Is_Windows::Const {
		Hosted::Process::Spawn::Detached(
			&Hosted::Process::Specification::Specification::New("cmd")
				.With_Arguments(["/C", "start", "", URI])
				.With_Stdin(Hosted::Process::Stdin::Stdin::Inherit)
				.With_Stdout(Hosted::Process::Output::Output::Inherit)
				.With_Stderr(Hosted::Process::Output::Output::Inherit),
		)
	} else {
		Hosted::Process::Spawn::Detached(
			&Hosted::Process::Specification::Specification::New("xdg-open")
				.With_Arguments([URI])
				.With_Stdin(Hosted::Process::Stdin::Stdin::Inherit)
				.With_Stdout(Hosted::Process::Output::Output::Inherit)
				.With_Stderr(Hosted::Process::Output::Output::Inherit),
		)
	};

	match Started {
		Ok(()) => Ok(()),

		Err(Error) => Err(format!("Failed to execute open command: {}", Error)),
	}
}
