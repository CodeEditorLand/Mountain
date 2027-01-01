//! # LibraryMountain::Command::Bootstrap::Registration::RegisterWorkbenchRelayCommands: relay route registration
//!
//! ## Contract
//!
//! - `Fn(&Arc<ApplicationState>, Option<&Arc<dyn
//!   CommandRelay::RelayCommandRelay>>)`: inserts every workbench-internal
//!   `_workbench.*` command id whose generated dispatch row is `Relay` (handler
//!   key `Relay`) into the command registry as
//!   `CommandHandler::TypesCommandHandler::Relay`.
//! - `MUST` register nothing when `Relay` is `None`: absence stays absence.
//!
//! ## Reactor mode
//!
//! Under `ReactorRegistry` the command registry writer is async, so `Fn` is an
//! `async fn` and awaits each typed `RegisterCommand` command. Default mode
//! keeps the synchronous signature and uses the registry's synchronous
//! `RegisterCommand` writer (the one command-map authority in both modes).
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
	ApplicationState: &Arc<ApplicationState>,

	Relay: Option<
		&Arc<dyn crate::Command::Relay::CommandRelay::RelayCommandRelay>,
	>,
) {
	let Some(Relay) = Relay else {
		return;
	};

	for Command in RelayCommandIDs() {
		ApplicationState.Extension.Registry.RegisterCommand(
			Command.to_string(),
			CommandHandler::TypesCommandHandler::Relay(Arc::clone(Relay)),
		);

		if let Err(Cause) = crate::Environment::Core::ObjectOwnership::Register(
			Common::Generated::ObjectOwnership::Command,
			Command,
			"sky:command-relay",
		) {
			crate::dev_log!(
				"object-ownership",
				"[ObjectOwnership] relay command `{}` registration refused: {} ({})",
				Command,
				Cause,
				Cause.Code()
			);
		}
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
	ApplicationState: &Arc<ApplicationState>,

	Relay: Option<
		&Arc<dyn crate::Command::Relay::CommandRelay::RelayCommandRelay>,
	>,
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
				CommandHandler::TypesCommandHandler::Relay(Arc::clone(Relay)),
			)
			.await;

		if let Err(Cause) = crate::Environment::Core::ObjectOwnership::Register(
			Common::Generated::ObjectOwnership::Command,
			Command,
			"sky:command-relay",
		) {
			crate::dev_log!(
				"object-ownership",
				"[ObjectOwnership] relay command `{}` registration refused: {} ({})",
				Command,
				Cause,
				Cause.Code()
			);
		}
	}
}

/// Workbench-internal command ids that Sky's own command service owns and that
/// Mountain mirrors as relay routes. The ids come from the generated command
/// dispatch rows whose dispatch is `Relay` and whose handler key is `Relay`;
/// only `_workbench.pickWorkspaceFolder` stays native in Mountain and is
/// therefore excluded from the relay set.
fn RelayCommandIDs() -> Vec<&'static str> {
	crate::Command::Registry::Contribution_Gateway_Relay_IDs()
		.into_iter()
		.filter(|Command| {
			*Command
				!= crate::Command::Registry::ID::_workbench_pickWorkspaceFolder
		})
		.collect()
}

use std::sync::Arc;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Environment::CommandProvider::Types::CommandHandler,
};
