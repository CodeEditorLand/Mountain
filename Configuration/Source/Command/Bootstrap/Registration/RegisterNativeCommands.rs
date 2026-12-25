//! # LibraryMountain::Command::Bootstrap::Registration::RegisterNativeCommands: native registration
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <ApplicationState>, <Relay>) -> Result<(),
//!   Error_Common::Enum>`: registers the local
//!   `mountain.helloWorld`/`mountain.openFile` handlers, the native
//!   `_workbench.pickWorkspaceFolder` picker, the routes from
//!   `Command::Registry::Routes()` (`Knowledge.redb`). The former native
//!   explorer tree-view provider registration (`workbench.view.explorer`) was
//!   removed as unreachable dead scaffolding: the workbench owns its Explorer
//!   view and no Sky/IPC route ever pulls a tree view with that id.
//! - `MUST` register the workbench-internal `_workbench.*` commands (other than
//!   the native `_workbench.pickWorkspaceFolder`) as relay routes only where
//!   `Capability/CommandRelay` is composed and `Relay` is `Some` (mechanism:
//!   `#[Rail::when]` plus `RegisterWorkbenchRelayCommands::Fn`).
//! - `MUST` skip a route whose capability this composition lacks, whose handler
//!   is unknown or whose store state is `Refused` (mechanism:
//!   `match`/`continue`).
//! - `MUST` register relay-owned routes (`CloseDocument`, `OpenWalkthrough`)
//!   only when `Relay` is `Some` (mechanism: `match` on `Relay.as_ref()`).
//! - Always returns `Ok(())`: the body has no `Err` path.
//!
//! ## Limits
//!
//! - `ValidateCommandParameters` runs at execution time in
//!   `Environment::CommandProvider::ExecuteCommand`; the registration step
//!   validates nothing beyond the handler table.
//! - Native command registration only seeds the command registry; execution and
//!   validation live in `Environment::CommandProvider`.

/// Registers the native commands, generated routes and explorer tree-view
/// provider with the application state.
///
/// Always returns `Ok(())`; unknown capabilities or handlers and `Refused`
/// routes are skipped.
#[Rail::gated]
pub fn Fn(
	AppHandle:&AppHandle<Wry>,

	ApplicationState:&Arc<ApplicationState>,

	Relay:crate::Command::Composition::Relay,
) -> Result<(), Error_Common::Enum> {
	// --- Command Registration ---
	dev_log!("commands", "[Bootstrap] Registering native commands...");

	// Local commands (not VS Code's catalogue): authored here. The one
	// exception is `_workbench.pickWorkspaceFolder`, a VS Code catalogue id
	// implemented natively because the picker needs the workspace state and
	// the quick-pick request/reply channel.
	//
	// An extension's own commands are not listed here either - the extension
	// registers them through Cocoon's `registerCommand` and Mountain serves
	// them as `Proxied` routes. Pre-registering one would shadow the
	// extension's registration, so the
	// `Constructive::Requirement::Requirements_Test::Models::mountain_routes_come_from_store`
	// test (`#[test] fn Fn()`) refuses it by name.
	for (Command, Handler) in [
		(
			"mountain.helloWorld",
			CommandHandler::Enum::Native(CommandHelloWorld::Fn),
		),
		(
			"mountain.openFile",
			CommandHandler::Enum::Native(CommandOpenFile::Fn),
		),
		(
			crate::Command::Registry::ID::_workbench_pickWorkspaceFolder,
			CommandHandler::Enum::Native(CommandPickWorkspaceFolder::Fn),
		),
	] {
		let _ = ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.insert(Command.to_string(), Handler);
	}

	// Workbench-internal commands are owned by Sky's own command service.
	// Register them as relay routes so extension calls get Sky's result back
	// instead of a fire-and-forget ack or `CommandNotFound`. The helper is
	// compiled only where the relay capability exists and does nothing when
	// the composition supplies no relay.
	#[Rail::when("Capability/CommandRelay")]
	let _ =
		RegisterWorkbenchRelayCommands::Fn(ApplicationState, Relay.as_ref());

	// VS Code commands come from Store::Route (Knowledge.redb): command ->
	// handler, owner, required capability. A route whose capability this
	// composition does not provide is not registered - absence stays absence,
	// never a fake success.
	for (Command, Handler, Capability, State) in
		crate::Command::Registry::Routes()
	{
		// `Refused` is the store's decision not to serve this command in any
		// composition; honour it rather than registering it as if routed.
		if State == "Refused" {
			continue;
		}

		if !(match Capability {
			"" => true,

			#[Rail::when("Capability/CommandRelay")]
			"CommandRelay" => Relay.is_some(),

			Other => {
				dev_log!(
					"commands",
					"[Bootstrap] route `{}` names unknown capability `{}`",
					Command,
					Other
				);

				false
			},
		}) {
			continue;
		}

		let Handler_Enum = match Handler {
			"OpenFile" => CommandHandler::Enum::Native(CommandOpenFile::Fn),

			"SaveDocument" => {
				CommandHandler::Enum::Native(CommandSaveDocument::Fn)
			},

			"FormatDocument" => {
				CommandHandler::Enum::Native(CommandFormatDocument::Fn)
			},

			"ReloadWindow" => {
				CommandHandler::Enum::Native(CommandReloadWindow::Fn)
			},

			#[Rail::when("Capability/CommandRelay")]
			"CloseDocument" | "OpenWalkthrough" => {
				match Relay.as_ref() {
					Some(Relay) => {
						CommandHandler::Enum::Relay(Arc::clone(Relay))
					},

					None => continue,
				}
			},

			"SetContext" => CommandHandler::Enum::Native(CommandSetContext::Fn),

			"VSCodeOpen" => {
				CommandHandler::Enum::Native(VSCodeOpen::CommandVSCodeOpen::Fn)
			},

			Other => {
				dev_log!(
					"commands",
					"[Bootstrap] route `{}` names unknown handler `{}`",
					Command,
					Other
				);

				continue;
			},
		};

		let _ = ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.insert(Command.to_string(), Handler_Enum);
	}

	let mut CommandCount = 0usize;

	let _ = ApplicationState
		.Extension
		.Registry
		.CommandRegistry
		.scan::<String, ()>(.., |_, _| {
			CommandCount += 1;

			std::ops::ControlFlow::Continue(())
		});

	dev_log!(
		"commands",
		"[Bootstrap] {} native commands registered.",
		CommandCount
	);

	// --- Command Validation ---
	dev_log!(
		"commands",
		"[Bootstrap] Command validation runs at execution time \
		 (ValidateCommandParameters); {} native commands registered.",
		CommandCount
	);

	Ok(())
}

use std::sync::Arc;

use Common::Error::Common as Error_Common;
use tauri::{AppHandle, Wry};

use super::{
	super::Commands::{
		CommandFormatDocument,
		CommandHelloWorld,
		CommandOpenFile,
		CommandReloadWindow,
		CommandSaveDocument,
		CommandSetContext,
		PickWorkspaceFolder::CommandPickWorkspaceFolder,
		VSCodeOpen,
	},
	RegisterWorkbenchRelayCommands,
};
use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	Environment::CommandProvider::Types::CommandHandler,
	dev_log,
};
