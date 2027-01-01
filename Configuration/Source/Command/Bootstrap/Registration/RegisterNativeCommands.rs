//! # LibraryMountain::Command::Bootstrap::Registration::RegisterNativeCommands: native registration
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <ApplicationState>, <Relay>) -> Result<(),
//!   Error_Common::Enum>`: registers the three authored host-boundary local
//!   handlers (`mountain.helloWorld`, `mountain.openFile`, the native
//!   `_workbench.pickWorkspaceFolder` picker), the workbench-internal relay
//!   rows and the route-backed dispatch rows from
//!   `Command::Registry::Contribution_Gateway_Routed()`
//!   (`ContributionRegistry.rs`, derived from the typed command, contribution
//!   and route facts).
//! - Registration follows the generated dispatch class: a `Native` row binds
//!   its handler key through the authored host-boundary table
//!   (`Native_Handler_Of`), a `Relay` row binds the composed relay, and a row
//!   whose capability this composition lacks or whose store state is `Refused`
//!   is skipped. The binding gate test refuses a routed handler key with no
//!   authored handler, so unknown keys never fall through silently.
//! - `MUST` register the workbench-internal `_workbench.*` commands (other than
//!   the native `_workbench.pickWorkspaceFolder`) as relay routes only where
//!   `Capability/CommandRelay` is composed and `Relay` is `Some` (mechanism:
//!   `#[Rail::when]` plus `RegisterWorkbenchRelayCommands::Fn`).
//! - `MUST` skip a route whose capability this composition lacks, whose handler
//!   is unknown or whose store state is `Refused` (mechanism:
//!   `match`/`continue`).
//! - Always returns `Ok(())`: the body has no `Err` path.
//!
//! ## Reactor mode
//!
//! Under `ReactorRegistry` the command registry writers are async typed
//! commands, so `Fn` is an `async fn` and awaits every `RegisterCommand`
//! reply before counting. Default mode keeps the synchronous signature and
//! direct inserts.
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
#[cfg(not(feature = "ReactorRegistry"))]
#[Rail::gated]
pub fn Fn(
	AppHandle: &AppHandle<Wry>,

	ApplicationState: &Arc<ApplicationState>,

	Relay: crate::Command::Composition::Relay,
) -> Result<(), Error_Common::ErrorCommon> {
	// --- Command Registration ---
	dev_log!("commands", "[Bootstrap] Registering native commands...");

	for (Command, Handler) in LocalHandlers() {
		let _ = ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.insert(Command.to_string(), Handler);

		crate::Environment::Core::ObjectOwnership::Register_Command(Command);
	}

	// Workbench-internal commands are owned by Sky's own command service.
	// Register them as relay routes so extension calls get Sky's result back
	// instead of a fire-and-forget ack or `CommandNotFound`. The helper is
	// compiled only where the relay capability exists and does nothing when
	// the composition supplies no relay.
	#[Rail::when("Capability/CommandRelay")]
	let _ =
		RegisterWorkbenchRelayCommands::Fn(ApplicationState, Relay.as_ref());

	for (Command, Handler) in RouteHandlers(&Relay) {
		let _ = ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.insert(Command.clone(), Handler);

		crate::Environment::Core::ObjectOwnership::Register_Command(&Command);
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

/// Registers the native commands, generated routes and explorer tree-view
/// provider with the application state.
///
/// # Reactor mode
///
/// Under `ReactorRegistry` this is an `async fn`: each registration is a typed
/// `RegisterCommand` command awaited through the command registry reactor, and
/// the count is read from the latest immutable snapshot via `WithCommands`.
/// The default mode signature is the synchronous function above.
///
/// Always returns `Ok(())`; unknown capabilities or handlers and `Refused`
/// routes are skipped.
#[cfg(feature = "ReactorRegistry")]
#[Rail::gated]
pub async fn Fn(
	AppHandle: &AppHandle<Wry>,

	ApplicationState: &Arc<ApplicationState>,

	Relay: crate::Command::Composition::Relay,
) -> Result<(), Error_Common::ErrorCommon> {
	// --- Command Registration ---
	dev_log!("commands", "[Bootstrap] Registering native commands...");

	for (Command, Handler) in LocalHandlers() {
		ApplicationState
			.Extension
			.Registry
			.RegisterCommand(Command.to_string(), Handler)
			.await;

		crate::Environment::Core::ObjectOwnership::Register_Command(Command);
	}

	// Workbench-internal commands are owned by Sky's own command service.
	// Register them as relay routes so extension calls get Sky's result back
	// instead of a fire-and-forget ack or `CommandNotFound`. The helper is
	// compiled only where the relay capability exists and does nothing when
	// the composition supplies no relay.
	#[Rail::when("Capability/CommandRelay")]
	let _ =
		RegisterWorkbenchRelayCommands::Fn(ApplicationState, Relay.as_ref())
			.await;

	for (Command, Handler) in RouteHandlers(&Relay) {
		ApplicationState
			.Extension
			.Registry
			.RegisterCommand(Command.clone(), Handler)
			.await;

		crate::Environment::Core::ObjectOwnership::Register_Command(&Command);
	}

	let CommandCount =
		ApplicationState.Extension.Registry.WithCommands(|Commands| {
			let mut Count = 0usize;

			let _ = Commands.scan::<String, ()>(.., |_, _| {
				Count += 1;

				std::ops::ControlFlow::Continue(())
			});

			Count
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

/// Local commands (not VS Code's catalogue): authored here. The one exception
/// is `_workbench.pickWorkspaceFolder`, a VS Code catalogue id implemented
/// natively because the picker needs the workspace state and the quick-pick
/// request/reply channel.
///
/// An extension's own commands are not listed here either: the generated
/// dispatch table classifies manifest and ext-host API rows as `ExtHostProxy`,
/// so Mountain proxies them to the extension host instead of shadowing the
/// extension's registration. The
/// `Constructive::Requirement::Requirements_Test::Models::mountain_routes_come_from_store`
/// test (`#[test] fn Fn()`) refuses a pre-registered extension command by name.
fn LocalHandlers() -> [(&'static str, CommandHandler<Wry>); 3] {
	[
		("mountain.helloWorld", CommandHandler::Native(CommandHelloWorld::Fn)),
		("mountain.openFile", CommandHandler::Native(CommandOpenFile::Fn)),
		(
			crate::Command::Registry::ID::_workbench_pickWorkspaceFolder,
			CommandHandler::Native(CommandPickWorkspaceFolder::Fn),
		),
	]
}

/// Authored host-boundary native route handlers keyed by the generated route
/// handler key. These are the irreducible Rust actions (open, save, format,
/// reload, setContext, vscode.open); route-to-handler-key, dispatch
/// classification and the binding gate are generated from the typed rows.
#[Rail::gated]
fn Native_Handler_Of(Handler_Key: &str) -> Option<CommandHandler<Wry>> {
	match Handler_Key {
		"OpenFile" => Some(CommandHandler::Native(CommandOpenFile::Fn)),

		"SaveDocument" => Some(CommandHandler::Native(CommandSaveDocument::Fn)),

		"FormatDocument" => {
			Some(CommandHandler::Native(CommandFormatDocument::Fn))
		},

		"ReloadWindow" => Some(CommandHandler::Native(CommandReloadWindow::Fn)),

		"SetContext" => Some(CommandHandler::Native(CommandSetContext::Fn)),

		"VSCodeOpen" => {
			Some(CommandHandler::Native(VSCodeOpen::CommandVSCodeOpen::Fn))
		},

		_ => None,
	}
}

/// Resolves the route-backed descriptors from the generated command dispatch
/// rows (`Command::Registry::Contribution_Gateway_Routed()`): a `Native` row
/// binds its handler key through `Native_Handler_Of`, a `Relay` row binds the
/// composed relay, and `Refused` rows or rows whose capability this composition
/// lacks are skipped. An unknown handler key is logged and refused by the
/// binding gate test instead of falling through silently.
#[Rail::gated]
fn RouteHandlers(
	Relay: &crate::Command::Composition::Relay,
) -> Vec<(String, CommandHandler<Wry>)> {
	let mut Handlers = Vec::new();

	for Descriptor in crate::Command::Registry::Contribution_Gateway_Routed() {
		let Command = Descriptor.ID;

		let Capability = Descriptor.Capability;

		// `Refused` is the store's decision not to serve this command in any
		// composition; honour it rather than registering it as if routed.
		if Descriptor.State == "Refused" {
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

		let Handler_Enum = match Descriptor.Dispatch {
			ContributionCommandDispatch::Native => {
				match Native_Handler_Of(Descriptor.Handler_Key) {
					Some(Handler) => Handler,

					None => {
						dev_log!(
							"commands",
							"[Bootstrap] route `{}` names unknown native \
							 handler `{}`",
							Command,
							Descriptor.Handler_Key
						);

						continue;
					},
				}
			},

			ContributionCommandDispatch::Relay => {
				match Relay.as_ref() {
					Some(Relay) => CommandHandler::Relay(Arc::clone(Relay)),

					None => continue,
				}
			},

			Other => {
				dev_log!(
					"commands",
					"[Bootstrap] route `{}` has non-route dispatch `{}`",
					Command,
					Other.As_Str()
				);

				continue;
			},
		};

		Handlers.push((Command.to_string(), Handler_Enum));
	}

	Handlers
}

#[cfg(test)]
mod Test {
	use crate::Command::Registry::{
		Contribution_Gateway_Routed,
		ContributionCommandDispatch,
	};

	/// Every routed native handler key binds exactly one authored host-boundary
	/// action and every routed relay row carries the relay capability; an
	/// unknown handler key fails this gate instead of falling through at
	/// runtime.
	#[test]
	fn routed_handler_keys_bind_authored_host_actions() {
		for Descriptor in Contribution_Gateway_Routed() {
			match Descriptor.Dispatch {
				ContributionCommandDispatch::Native => {
					assert!(
						super::Native_Handler_Of(Descriptor.Handler_Key)
							.is_some(),
						"route {} names unknown native handler {}",
						Descriptor.ID,
						Descriptor.Handler_Key
					)
				},

				ContributionCommandDispatch::Relay => {
					assert_eq!(
						Descriptor.Capability, "CommandRelay",
						"relay route {} needs CommandRelay capability",
						Descriptor.ID
					)
				},

				Other => {
					panic!(
						"routed row {} has non-route dispatch {}",
						Descriptor.ID,
						Other.As_Str()
					)
				},
			}
		}
	}

	/// The three authored local natives remain the only non-catalog handlers;
	/// the picker id comes from the generated id constants, never a literal.
	#[test]
	fn local_native_ids_use_generated_constants() {
		let Handlers = super::LocalHandlers();

		assert_eq!(Handlers.len(), 3);

		assert_eq!(
			Handlers[2].0,
			crate::Command::Registry::ID::_workbench_pickWorkspaceFolder
		);
	}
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
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Command::Registry::ContributionCommandDispatch,
	Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler,
	dev_log,
};
