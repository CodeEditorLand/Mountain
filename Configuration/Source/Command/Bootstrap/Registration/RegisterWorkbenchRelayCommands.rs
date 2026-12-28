//! # LibraryMountain::Command::Bootstrap::Registration::RegisterWorkbenchRelayCommands: relay route registration
//!
//! ## Contract
//!
//! - `Fn(&Arc<ApplicationState>, Option<&Arc<dyn CommandRelay::Trait>>)`:
//!   inserts every workbench-internal `_workbench.*` command id into the
//!   command registry as `CommandHandler::Enum::Relay`.
//! - `MUST` register nothing when `Relay` is `None`: absence stays absence.
//!
//! ## Reactor mode
//!
//! Under `ReactorRegistry` the command registry writer is async, so `Fn` is an
//! `async fn` and awaits each typed `RegisterCommand` command. Default mode
//! keeps the synchronous signature and direct inserts.
//!
//! ## Limits
//!
//! - Compiled only where `Capability/CommandRelay` is composed: the relay
//!   handler variant does not exist in a headless build.

/// Registers the workbench-internal commands that Sky's own command service
/// owns as relay routes.
///
/// Only compiled and called where `Capability/CommandRelay` is composed: the
/// relay handler variant does not exist in a headless build. A composition
/// that supplies no relay registers nothing, so absence stays absence.
#[cfg(not(feature = "ReactorRegistry"))]
#[Rail::when("Capability/CommandRelay")]
pub(in crate::Command::Bootstrap) fn Fn(
	ApplicationState:&Arc<ApplicationState>,

	Relay:Option<&Arc<dyn crate::Command::Relay::CommandRelay::Trait>>,
) {
	let Some(Relay) = Relay else {
		return;
	};

	for Command in RelayCommandIDs() {
		let _ = ApplicationState.Extension.Registry.CommandRegistry.insert(
			Command.to_string(),
			CommandHandler::Enum::Relay(Arc::clone(Relay)),
		);
	}
}

/// Registers the workbench-internal commands that Sky's own command service
/// owns as relay routes.
///
/// # Reactor mode
///
/// Under `ReactorRegistry` this is an `async fn`: each relay command is
/// registered through the typed `RegisterCommand` command and its reply is
/// awaited before moving to the next id. Default mode keeps the synchronous
/// signature.
#[cfg(feature = "ReactorRegistry")]
#[Rail::when("Capability/CommandRelay")]
pub(in crate::Command::Bootstrap) async fn Fn(
	ApplicationState:&Arc<ApplicationState>,

	Relay:Option<&Arc<dyn crate::Command::Relay::CommandRelay::Trait>>,
) {
	let Some(Relay) = Relay else {
		return;
	};

	for Command in RelayCommandIDs() {
		ApplicationState
			.Extension
			.Registry
			.RegisterCommand(
				Command.to_string(),
				CommandHandler::Enum::Relay(Arc::clone(Relay)),
			)
			.await;
	}
}

/// Workbench-internal command ids that Sky's own command service owns and that
/// Mountain mirrors as relay routes. The ids come from the generated
/// contribution registry (`_workbench.*` rows of `CONTRIBUTION_COMMANDS`);
/// only `_workbench.pickWorkspaceFolder` stays native in Mountain and is
/// therefore excluded from the relay set.
fn RelayCommandIDs() -> Vec<&'static str> {
	crate::Command::Registry::CONTRIBUTION_WORKBENCH_COMMAND_IDS
		.iter()
		.copied()
		.filter(|Command| {
			*Command
				!= crate::Command::Registry::ID::_workbench_pickWorkspaceFolder
		})
		.collect()
}

use std::sync::Arc;

use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	Environment::CommandProvider::Types::CommandHandler,
};
