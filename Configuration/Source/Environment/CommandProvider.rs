//! # LibraryMountain::Environment::CommandProvider: command execution provider
//!
//! ## Contract
//!
//! - `Command::Executor::Trait` for `MountainEnvironment`: looks a command id
//!   up in the registry and dispatches to a native Rust handler, a sidecar
//!   proxy via Vine (`$ExecuteContributedCommand`, 30 s), or a UI relay where
//!   `Capability/CommandRelay` is composed.
//! - `ExecuteCommand(<ID>, <Argument>) -> Result<Value, Error_Common::Enum>`:
//!   returns the native handler result, the awaited UI result for relay
//!   commands, or `Value::Null` for recognized no-op commands.
//! - Relay commands are dispatched through `CommandRelay::ExecuteAwait`, which
//!   emits `sky://command/execute` with a `RequestIdentifier` and awaits the
//!   matching `ResolveUIRequest` reply; arguments are normalized into the
//!   positional array Sky's `ICommandService.executeCommand` expects.
//! - `ExecuteCommand(<ID>, <Argument>)` accepts either the legacy single-value
//!   argument or a positional argument array (the IPC/MainThread shapes); the
//!   full array reaches the relay and sidecar proxy, a multi-argument array
//!   reaches a native handler intact, and a one-element array is unwrapped to
//!   its element so single-argument native handlers keep their scalar shape.
//!   Parameter validation inspects the first array element.
//! - `MUST` treat view-action auto-commands, workbench-internal no-ops and
//!   activation-race commands as silent no-ops.
//! - `MUST` retry once after lazy activation: send `$activateByEvent`
//!   `onCommand:<ID>` to `cocoon-main`, yield 20 ms, then re-read the registry.
//! - Refuses unknown command ids when no no-op fallback or contributing
//!   extension applies (mechanism: `Result` returning `CommandNotFound`).
//!
//! ## Limits
//!
//! - Does not guarantee delivery to a disconnected sidecar: Vine errors become
//!   `IPCError`.
//! - Lazy activation scans the cached `ScannedExtensions` registry; no IPC is
//!   performed to discover the contributing extension.
//! - The relay arm exists only when `Capability/CommandRelay` is composed.
//! - Relay commands wait for Sky's `ResolveUIRequest` reply (up to 300 s); a
//!   missing renderer listener surfaces as `CommandExecution`.
//! - `LookupCommandContributingExtension` lives here because only this entry
//!   reads it.
//!
//! Cohesive mechanism: CommandHandler, its Clone impl, the Executor::Trait
//! impl and LookupCommandContributingExtension share one dispatch path.

use std::{future::Future, pin::Pin, sync::Arc};

use Common::{
	Command::{Executor, Executor::Trait as _},
	Error::Common as Error_Common,
	IPC::DTO::Target,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Runtime, WebviewWindow};
use Vine::Client;

use super::MountainEnvironment::MountainEnvironment;
use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};
#[Rail::when("Capability/CommandRelay")]
use crate::Command::Relay::CommandRelay;

/// Command dispatch strategy.
///
/// Commands are either implemented as native Rust functions or
/// delegated to extension sidecar processes via RPC.
#[Rail::gated]
pub enum CommandHandler<R:Runtime + 'static> {
	/// A command handled by a native, asynchronous Rust function.
	Native(
		/// The native handler function.
		fn(
			AppHandle<R>,

			WebviewWindow<R>,

			Arc<ApplicationRunTime>,

			Value,
		)
			-> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>>,
	),

	/// A command implemented in an extension and proxied to a sidecar.
	Proxied {
		/// Sidecar that owns the extension host.
		SideCarIdentifier:String,

		/// Command identifier inside the extension host.
		CommandIdentifier:String,
	},

	/// A command owned by the UI side, reached through the composition's
	/// relay. Registered only where a relay exists - see `Command::Relay`.
	/// Carries no logic: the owner holds the behaviour, this holds the id.
	///
	/// Absent, not merely skipped, where the composition composes no relay:
	/// the variant does not exist, so a stray reference is a compile error.
	#[Rail::when("Capability/CommandRelay")]
	Relay(Arc<dyn CommandRelay>),
}

impl<R:Runtime> Clone for CommandHandler<R> {
	#[Rail::gated]
	fn clone(&self) -> Self {
		match self {
			Self::Native(Function) => Self::Native(*Function),

			Self::Proxied { SideCarIdentifier, CommandIdentifier } => {
				Self::Proxied {
					CommandIdentifier:CommandIdentifier.clone(),

					SideCarIdentifier:SideCarIdentifier.clone(),
				}
			},

			#[Rail::when("Capability/CommandRelay")]
			Self::Relay(Relay) => Self::Relay(Relay.clone()),
		}
	}
}

#[async_trait]
impl Executor::Trait for MountainEnvironment {
	/// Executes a registered command by dispatching it to the appropriate
	/// handler.
	#[Rail::gated]
	async fn ExecuteCommand(
		&self,

		CommandIdentifier:String,

		Argument:Value,
	) -> Result<Value, Error_Common::Enum> {
		let HandlerInfoOption = self
			.ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.read(&CommandIdentifier, |_, Handler| Handler.clone());

		match HandlerInfoOption {
			// A UI-owned command: the owner holds the behaviour, so there is
			// nothing to compute here - hand the id across the bridge and
			// wait for the UI's result. The relay is only in the registry
			// where the composition has one, so this arm cannot fire in a
			// composition without a UI side.
			#[Rail::when("Capability/CommandRelay")]
			Some(CommandHandler::Relay(Relay)) => {
				let RelayResult = Relay
					.ExecuteAwait(&CommandIdentifier, RelayArguments(Argument))
					.await;

				let Result = RelayResult.map_err(|Error| {
					Error_Common::Enum::CommandExecution {
						CommandIdentifier,
						Reason:Error,
					}
				})?;

				return Ok(Result);
			},

			Some(CommandHandler::Native(Function)) => {
				// Per-execution line. The setContext dominator is already
				// gated in Command/Bootstrap.rs; other native commands
				// (openWalkthrough, etc.) fire rarely enough that the
				// surviving tag volume is low, but `commands-verbose`
				// keeps this opt-in for consistency.
				dev_log!(
					"commands-verbose",
					"[CommandProvider] Executing NATIVE command '{}'.",
					CommandIdentifier
				);

				// Validate the argument shape before running the handler:
				// a missing URI / context key / save target refuses with
				// `CommandExecution` instead of reaching the handler and
				// failing later (or silently succeeding).
				//
				// Multi-argument callers (the IPC and MainThread shapes)
				// deliver a positional array. The parameter contracts in
				// `ValidateCommandParameters` describe the command's first
				// argument, so validate that element while the handler below
				// still receives the full array.
				let ValidationArgument:&Value = Argument
					.as_array()
					.and_then(|Items| Items.first())
					.unwrap_or(&Argument);

				crate::Command::Bootstrap::ValidateCommandParameters(
					&CommandIdentifier,
					ValidationArgument,
				)
				.map_err(|Reason| {
					Error_Common::Enum::CommandExecution {
						CommandIdentifier:CommandIdentifier.clone(),

						Reason,
					}
				})?;

				let RunTime:Arc<ApplicationRunTime> = self
					.ApplicationHandle
					.state::<Arc<ApplicationRunTime>>()
					.inner()
					.clone();

				let MainWindow = self
					.ApplicationHandle
					.get_webview_window("main")
					.ok_or_else(|| {
						Error_Common::Enum::UserInterfaceInteraction {
							Reason:"Main window not found for command \
							        execution"
								.into(),
						}
					})?;

				Function(
					self.ApplicationHandle.clone(),
					MainWindow,
					RunTime,
					NativeArgument(Argument),
				)
				.await
				.map_err(|Error| {
					Error_Common::Enum::CommandExecution {
						CommandIdentifier,
						Reason:Error,
					}
				})
			},

			Some(CommandHandler::Proxied {
				SideCarIdentifier,
				CommandIdentifier: ProxiedCommandIdentifier,
			}) => {
				dev_log!(
					"commands-verbose",
					"[CommandProvider] Executing PROXIED command '{}' on \
					 sidecar '{}'.",
					CommandIdentifier,
					SideCarIdentifier
				);

				Client::SendRequest::Fn(
					&SideCarIdentifier,
					format!(
						"{}$ExecuteContributedCommand",
						Target::Enum::ExtHostCommands.GetTargetPrefix()
					),
					json!([ProxiedCommandIdentifier, Argument]),
					30000,
				)
				.await
				.map_err(|Error| {
					Error_Common::Enum::IPCError {
						Description:Error.to_string(),
					}
				})
			},

			None => {
				// VS Code auto-registers `<viewID>.focus`,
				// `<viewID>.resetViewLocation`, and `<viewID>.removeView`
				// commands when a view is contributed via the view registry.
				// Land's webview.registerView bypasses that registry and
				// emits a Tauri event instead, so the focus commands never
				// get inserted. Extensions (gitlens in particular) call
				// `commands.executeCommand('<their-view-id>.focus')` on
				// user gesture; the Cocoon try/catch swallows the error,
				// but the red `error:` log noise here is misleading. Treat
				// these well-known auto-generated suffixes as silent no-ops.
				if CommandIdentifier.ends_with(".focus")
					|| CommandIdentifier.ends_with(".resetViewLocation")
					|| CommandIdentifier.ends_with(".removeView")
				{
					// Once-per-command-id so the no-op fallback doesn't
					// generate an N-line trail through the dev log every
					// time the user clicks a view-action button. The
					// first occurrence still fires (documents the probe
					// shape); subsequent invocations of the same command
					// are silent.
					crate::IPC::DevLog::DebugOnce::Fn(
						"commands",
						&format!("view-action-noop:{}", CommandIdentifier),
						&format!(
							"[CommandProvider] View-action command '{}' not \
							 registered; treating as no-op (auto-generated by \
							 view registry in stock VS Code).",
							CommandIdentifier
						),
					);

					return Store::Discard::Ack_With::<Error_Common::Enum>(
						Store::Discard::Reason::New(
							"Environment:CommandProvider",
						),
					);
				}

				// Workbench-internal commands that stock VS Code registers on
				// the renderer side via `CommandsRegistry.registerCommand(...)`
				// but that Land doesn't carry because the backing service
				// doesn't exist:
				//
				// - `getTelemetrySenderObject` - `vs/platform/telemetry/**`
				//   registers this so extensions can fetch a `TelemetrySender`
				//   via `commands.executeCommand`. Land has no telemetry
				//   backend, so returning null (no sender) matches the
				//   "telemetry disabled" code path every extension already
				//   defensively handles.
				// - `testing.clearTestResults` - registered by
				//   `vs/workbench/contrib/testing/browser/testExplorerActions.
				//   ts`. No test-explorer UI in Land today; null is the correct
				//   "nothing to clear" shape.
				//
				// Extensions that look these up defensively try/catch. The
				// only observable effect of the prior error return was the
				// red `error:` log line. Treat as silent no-ops until Land
				// grows the corresponding services.
				// Only truly non-forwardable, Mountain-private commands are
				// no-oped here. `workbench.action.*` and `editor.action.*`
				// commands are handled by the renderer-command forwarding
				// below so VS Code's own CommandsRegistry executes them.
				// Keep this list minimal: putting a workbench.action.* here
				// prevents it from reaching the renderer forwarding.
				if matches!(
					CommandIdentifier.as_str(),
					"getTelemetrySenderObject" | "testing.clearTestResults"
				) {
					crate::IPC::DevLog::DebugOnce::Fn(
						"commands",
						&format!(
							"workbench-internal-noop:{}",
							CommandIdentifier
						),
						&format!(
							"[CommandProvider] Workbench-internal command \
							 '{}' not registered; treating as no-op (Land has \
							 no backing service).",
							CommandIdentifier
						),
					);

					return Store::Discard::Ack_With::<Error_Common::Enum>(
						Store::Discard::Reason::New(
							"Environment:CommandProvider",
						),
					);
				}

				// Workbench renderer-side commands that VS Code's browser-side
				// `CommandsRegistry` handles. Forward via Tauri event to Sky so
				// the workbench's own command service can execute them.
				// `workbench.action.*`, `editor.action.*`, and friends fall
				// here when they're not already in Mountain's
				// native registry. Return null (void)
				// immediately - callers never await a meaningful
				// result from renderer commands. The event is caught by Sky's
				// `InstallCommands.ts` bridge.

				if CommandIdentifier.starts_with("workbench.action.")
					|| CommandIdentifier.starts_with("workbench.debug.")
					|| CommandIdentifier.starts_with("workbench.scm.")
					|| CommandIdentifier.starts_with("workbench.view.")
					|| CommandIdentifier.starts_with("editor.action.")
					|| CommandIdentifier.starts_with("vscode.diff")
					|| CommandIdentifier.starts_with("vscode.preview")
					|| CommandIdentifier.starts_with("vscode.openFolder")
				{
					use tauri::Emitter;

					// Re-use Sky's existing `sky://command/execute` channel so
					// the workbench's own `ICommandService.executeCommand` runs
					// the command in the renderer. Shape matches what
					// `InstallCommands.ts` expects: `{ id, args }`.

					let Payload = json!({ "args": (if Argument.is_null() {
						json!([])
					} else if Argument.is_array() {
						Argument.clone()
					} else {
						json!([Argument])
					}), "id": CommandIdentifier });

					match self.ApplicationHandle.get_webview_window("main") {
						Some(Window) => {
							let _ =
								Window.emit("sky://command/execute", Payload);
						},

						None => {},
					}

					dev_log!(
						"commands",
						"[CommandProvider] Renderer command '{}' forwarded to \
						 Sky.",
						CommandIdentifier
					);

					return Store::Discard::Ack_With::<Error_Common::Enum>(
						Store::Discard::Reason::New(
							"Environment:CommandProvider",
						),
					);
				}

				// TOCTOU race: Cocoon's `registerCommand` notification is
				// fire-and-forget async, so Mountain's registry doesn't
				// reflect a just-registered command for several ms. The
				// TypeScript extension's post-activation pipeline invokes
				// `_typescript.configurePlugin` within the same event-loop
				// tick as its own `registerCommand`; the intervening
				// executeCommand finds no handler and we emit an
				// alarming red error: line.
				//
				// These internal-underscore-prefixed commands (the VS Code
				// convention for "not-user-facing, extension-internal")
				// are all bootstrap-phase hooks the extension expects to
				// be safely droppable if the registry hasn't caught up yet.
				// Return Value::Null - the extension's own try/catch
				// takes the expected "not yet available" path. The next
				// user gesture triggers a fresh call that finds the
				// command registered normally.
				if CommandIdentifier.starts_with("_typescript.")
					|| CommandIdentifier.starts_with("_extensionHost.")
					|| CommandIdentifier
						.starts_with("_workbench.registerWebview")
					|| CommandIdentifier.ends_with(".activationCompleted")
					|| CommandIdentifier.ends_with(".activated")
					|| CommandIdentifier.ends_with(".ready")
				{
					dev_log!(
						"commands",
						"[CommandProvider] Activation-race command '{}' not \
						 yet in registry; returning null (extension will \
						 retry post-activation).",
						CommandIdentifier
					);

					return Store::Discard::Ack_With::<Error_Common::Enum>(
						Store::Discard::Reason::New(
							"Environment:CommandProvider",
						),
					);
				}

				// Lazy activation: stock VS Code fires
				// `$activateByEvent("onCommand:<cmd>")` whenever a
				// command-not-found lookup matches an extension's
				// declared activation events. The extension then
				// registers its command during activation, and the
				// second registry lookup succeeds. Without this flow,
				// any extension that gates on `onCommand:<id>` (e.g.
				// GitLens' primary commands, Roo-Cline's commands, Vim
				// mode toggles) never activates in response to a user
				// gesture - it just silently does nothing.
				if LookupCommandContributingExtension(self, &CommandIdentifier)
				{
					dev_log!(
						"commands",
						"[CommandProvider] Lazy activation for command '{}' - \
						 firing onCommand:{0}",
						CommandIdentifier
					);

					match Client::SendRequest::Fn(
						&"cocoon-main".to_string(),
						"$activateByEvent".to_string(),
						json!({ "activationEvent": format!("onCommand:{}", CommandIdentifier) }),
						30_000,
					)
					.await
					{
						Err(Error) => {
							dev_log!(
								"commands",
								"warn: [CommandProvider] onCommand:{} \
								 activation failed: {}",
								CommandIdentifier,
								Error
							);
						},

						Ok(_) => {},
					}

					// The registerCommand channel-drain delivers within ~16 ms.
					// Yield for one frame so the batch flush lands before
					// the registry re-read below.
					tokio::time::sleep(std::time::Duration::from_millis(20))
						.await;

					let PostActivationHandler = self
						.ApplicationState
						.Extension
						.Registry
						.CommandRegistry
						.read(&CommandIdentifier, |_, Handler| Handler.clone());

					match PostActivationHandler {
						Some(Handler) => {
							match Handler {
								#[Rail::when("Capability/CommandRelay")]
								CommandHandler::Relay(Relay) => {
									let RelayResult = Relay
										.ExecuteAwait(
											&CommandIdentifier,
											RelayArguments(Argument),
										)
										.await;

									let Result =
										RelayResult.map_err(|Error| {
											Error_Common::Enum::CommandExecution {
											CommandIdentifier,
											Reason:Error,
										}
										})?;

									return Ok(Result);
								},

								CommandHandler::Native(Function) => {
									let MainWindow = self
										.ApplicationHandle
										.get_webview_window("main")
										.ok_or_else(|| {
											Error_Common::Enum::IPCError {
												Description:"Could not find \
												             main window for \
												             lazy-activated \
												             native command"
													.to_string(),
											}
										})?;

									let RunTime = self
										.ApplicationHandle
										.try_state::<Arc<ApplicationRunTime>>()
										.ok_or_else(|| {
											Error_Common::Enum::IPCError {
												Description:
													"ApplicationRunTime \
													 unavailable for \
													 lazy-activated native \
													 command"
														.to_string(),
											}
										})?;

									return Function(
										self.ApplicationHandle.clone(),
										MainWindow,
										(*RunTime).clone(),
										NativeArgument(Argument),
									)
									.await
									.map_err(|Error| {
										Error_Common::Enum::CommandExecution {
											CommandIdentifier,
											Reason:Error,
										}
									});
								},

								CommandHandler::Proxied {
									SideCarIdentifier,

									CommandIdentifier: ProxiedID,
								} => {
									return Client::SendRequest::Fn(
										&SideCarIdentifier,
										format!(
											"{}$ExecuteContributedCommand",
											Target::Enum::ExtHostCommands
												.GetTargetPrefix()
										),
										json!([ProxiedID, Argument]),
										30_000,
									)
									.await
									.map_err(|Error| {
										Error_Common::Enum::IPCError {
											Description:Error.to_string(),
										}
									});
								},
							}
						},

						None => {},
					}
				}

				dev_log!(
					"commands",
					"error: [CommandProvider] Command '{}' not found in \
					 registry.",
					CommandIdentifier
				);

				Err(Error_Common::Enum::CommandNotFound {
					Identifier:CommandIdentifier,
				})
			},
		}
	}

	/// Registers a command contributed by a sidecar process.
	async fn RegisterCommand(
		&self,

		SideCarIdentifier:String,

		CommandIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"commands",
			"[CommandProvider] Registering PROXY command '{}' from sidecar \
			 '{}'",
			CommandIdentifier,
			SideCarIdentifier
		);

		let _ =
			self.ApplicationState.Extension.Registry.CommandRegistry.insert(
				CommandIdentifier.clone(),
				CommandHandler::Proxied {
					CommandIdentifier,
					SideCarIdentifier,
				},
			);

		Ok(())
	}

	/// Unregisters a previously registered command.
	async fn UnregisterCommand(
		&self,

		_SideCarIdentifier:String,

		CommandIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"commands",
			"[CommandProvider] Unregistering command '{}'",
			CommandIdentifier
		);

		self.ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.remove(&CommandIdentifier);

		Ok(())
	}

	/// Gets a list of all currently registered command IDs.
	async fn GetAllCommands(&self) -> Result<Vec<String>, Error_Common::Enum> {
		dev_log!(
			"commands",
			"[CommandProvider] Getting all command identifiers."
		);

		Ok(self
			.ApplicationState
			.Extension
			.Registry
			.GetCommands()
			.into_keys()
			.collect())
	}
}

/// Return `true` when some scanned extension declares
/// `onCommand:<CommandIdentifier>` as one of its activation events. Used
/// by the lazy-activation fallback in `ExecuteCommand` - without this
/// check we'd fire an `$activateByEvent("onCommand:X")` for every
/// unknown command, which would cause Cocoon to log "no extension
/// matching event" for every typo. Scans the cached registry; no IPC.
fn LookupCommandContributingExtension(
	Environment:&MountainEnvironment,

	CommandIdentifier:&str,
) -> bool {
	let Event = format!("onCommand:{}", CommandIdentifier);

	let mut Found = false;

	let _ = Environment
		.ApplicationState
		.Extension
		.ScannedExtensions
		.ScannedExtensions
		.scan::<String, ()>(.., |_, Description| {
			match &Description.ActivationEvents {
				Some(Events) => {
					if Events.iter().any(|E| E == &Event) {
						Found = true;

						return std::ops::ControlFlow::Break(());
					}
				},

				None => {},
			}

			std::ops::ControlFlow::Continue(())
		});

	Found
}

/// Normalizes the value handed to a native command handler.
///
/// Multi-argument callers deliver a positional array, which a handler that
/// cares about positions inspects directly. A one-element array is unwrapped
/// to its element so single-argument native handlers keep the scalar shape
/// they already accept (e.g. `vscode.open(uri)` and
/// `workbench.action.files.save(uri)`).
fn NativeArgument(Argument:Value) -> Value {
	match Argument {
		Value::Array(mut Items) if Items.len() == 1 => Items.remove(0),

		Other => Other,
	}
}

/// Normalizes one command argument into the positional argument array Sky's
/// `ICommandService.executeCommand` expects.
///
/// A MainThread-shape call already arrives as an array of arguments; a single
/// non-array argument from the legacy shape is wrapped in a one-element array,
/// and null becomes the empty argument list so the renderer does not silently
/// drop it.
#[Rail::when("Capability/CommandRelay")]
fn RelayArguments(Argument:Value) -> Value {
	if Argument.is_null() {
		json!([])
	} else if Argument.is_array() {
		Argument
	} else {
		json!([Argument])
	}
}
