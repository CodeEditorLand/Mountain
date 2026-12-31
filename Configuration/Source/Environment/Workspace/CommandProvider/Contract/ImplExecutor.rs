//! # LibraryMountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor: leaf

#[async_trait]
impl Executor::CommandExecutor for MountainEnvironment {
	/// Executes a registered command by dispatching it to the appropriate
	/// handler.
	#[Rail::gated]
	async fn ExecuteCommand(
		&self,

		CommandIdentifier:String,

		Argument:Value,
	) -> Result<Value, Error_Common::ErrorCommon> {
		// Retain extension-set context keys so `sky:replay-events` can restore
		// them after a renderer reload. Extensions call `setContext` (mapped
		// by the ext host to `_setContext`); Mountain's native `setContext`
		// handler and the forwarded `_setContext` branch below both relay the
		// call to Sky fire-and-forget, so without retention the fresh
		// renderer's context-key service never learns keys such as
		// `git.state` again (the SCM view then stays on its "Scanning folder
		// for Git repositories..." welcome content).
		if CommandIdentifier == "_setContext"
			|| CommandIdentifier == "setContext"
		{
			if let Value::Array(Items) = &Argument {
				if let Some(Key) = Items.first().and_then(Value::as_str) {
					if !Key.is_empty() {
						crate::Command::ContextKeys::Record(
							Key,
							Items.get(1).unwrap_or(&Value::Null),
						);
					}
				}
			}
		}

		// Runtime effect ledger: one CommandExecuted effect per user-visible
		// command execution, correlated by the command identifier (the only
		// stable request key available on every executor arm). Internal
		// underscore-prefixed commands and context-key retention are not
		// user-visible effects and stay out of the ledger.
		if !CommandIdentifier.starts_with('_')
			&& CommandIdentifier != "setContext"
		{
			Common::Effect::Ledger::Record(
				Common::Effect::Ledger::Kind::CommandExecuted,
				&CommandIdentifier,
				&CommandIdentifier,
			);
		}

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

				return Ok(RelayResult.map_err(|Error| {
					Error_Common::ErrorCommon::CommandExecution {
						CommandIdentifier,
						Reason:Error,
					}
				})?);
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

				crate::Command::Bootstrap::Validation::ValidateCommandParameters::Fn(
					&CommandIdentifier,

					ValidationArgument,
				)
				.map_err(|Reason| {
					Error_Common::ErrorCommon::CommandExecution {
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
						Error_Common::ErrorCommon::UserInterfaceInteraction {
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
					Error_Common::ErrorCommon::CommandExecution {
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

				Client::Dispatch::SendRequest::Fn(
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
					Error_Common::ErrorCommon::IPCError {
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

					return Store::Foundation::Discard::Ack_With::Fn::<
						Error_Common::ErrorCommon,
					>(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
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

					return Store::Foundation::Discard::Ack_With::Fn::<
						Error_Common::ErrorCommon,
					>(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Environment:CommandProvider",
						),
					);
				}

				// Result-returning renderer API commands
				// (`vscode.execute*Provider`, semantic-token/notebook/prompt
				// providers and the test/inline-chat commands) must return
				// Sky's reply to the caller. Route them through the awaited UI
				// relay before the fire-and-forget emit below.
				#[Rail::when("Capability/CommandRelay")]
				{
					if IsAwaitedRendererCommand(&CommandIdentifier) {
						return RelayRendererCommand(
							&CommandIdentifier,

							Argument,

							&crate::Command::Relay::SkyCommandRelay::RelaySkyCommandRelay::New(
								self.ApplicationHandle.clone(),
							),
						)
						.await;
					}
				}

				// Void workbench renderer-side commands that VS Code's
				// browser-side `CommandsRegistry` handles. Forward via Tauri
				// event to Sky so the workbench's own command service can
				// execute them. `workbench.action.*`, `editor.action.*`,
				// `_setContext` and friends fall here when they're not already
				// in Mountain's native registry. Return null (void) immediately
				// - callers never await a meaningful result from these
				// renderer commands. The event is caught by Sky's
				// `InstallCommands.ts` bridge.

				if IsRendererForwardedCommand(&CommandIdentifier) {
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

					#[cfg(feature = "ReactorBestEffort")]
					{
						let EmitResult = self
							.ApplicationHandle
							.get_webview_window("main")
							.map(|Window| {
								Window
									.emit("sky://command/execute", Payload)
									.map_err(|Error| Error.to_string())
							});

						match ForwardRendererCommand(
							&CommandIdentifier,
							EmitResult,
						) {
							Ok(()) => {
								dev_log!(
									"commands",
									"[CommandProvider] Renderer command '{}' \
									 forwarded to Sky.",
									CommandIdentifier
								);

								return Store::Foundation::Discard::Ack_With::Fn::<
									Error_Common::ErrorCommon,

								>(
									Store::Foundation::Discard::Reason::DiscardReasonRow::New(
										"Environment:CommandProvider",
									),
								);
							},

							Err(Error) => {
								dev_log!(
									"commands",
									"warn: [CommandProvider] Renderer command \
									 '{}' could not be forwarded to Sky.",
									CommandIdentifier
								);

								return Err(Error);
							},
						}
					}

					#[cfg(not(feature = "ReactorBestEffort"))]
					{
						match self.ApplicationHandle.get_webview_window("main")
						{
							Some(Window) => {
								if let Err(Error) = Window
									.emit("sky://command/execute", Payload)
								{
									crate::dev_log!(
										"ipc",
										"warn: [SkyEmit] window emit failed: {:?}",
										Error
									);
								}
							},

							None => {},
						}

						dev_log!(
							"commands",
							"[CommandProvider] Renderer command '{}' forwarded \
							 to Sky.",
							CommandIdentifier
						);

						return Store::Foundation::Discard::Ack_With::Fn::<
							Error_Common::ErrorCommon,
						>(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Environment:CommandProvider",
							),
						);
					}

					use tauri::Emitter;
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

					return Store::Foundation::Discard::Ack_With::Fn::<
						Error_Common::ErrorCommon,
					>(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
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

					match Client::Dispatch::SendRequest::Fn(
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

									return Ok(RelayResult.map_err(
										|Error| {
											Error_Common::ErrorCommon::CommandExecution {
											CommandIdentifier,
											Reason:Error,
										}
										},
									)?);
								},

								CommandHandler::Native(Function) => {
									let MainWindow = self
										.ApplicationHandle
										.get_webview_window("main")
										.ok_or_else(|| {
											Error_Common::ErrorCommon::IPCError {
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
											Error_Common::ErrorCommon::IPCError {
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
										Error_Common::ErrorCommon::CommandExecution {
											CommandIdentifier,
											Reason:Error,
										}
									});
								},

								CommandHandler::Proxied {
									SideCarIdentifier,

									CommandIdentifier: ProxiedID,
								} => {
									return Client::Dispatch::SendRequest::Fn(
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
										Error_Common::ErrorCommon::IPCError {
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

				Err(Error_Common::ErrorCommon::CommandNotFound {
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
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"commands",
			"[CommandProvider] Registering PROXY command '{}' from sidecar \
			 '{}'",
			CommandIdentifier,
			SideCarIdentifier
		);

		#[cfg(feature = "ReactorRegistry")]
		{
			let CommandName = CommandIdentifier.clone();

			self.ApplicationState
				.Extension
				.Registry
				.RegisterCommand(
					CommandName,
					CommandHandler::Proxied {
						CommandIdentifier,
						SideCarIdentifier,
					},
				)
				.await;
		}

		#[cfg(not(feature = "ReactorRegistry"))]
		{
			let _ = self
				.ApplicationState
				.Extension
				.Registry
				.CommandRegistry
				.insert(
					CommandIdentifier.clone(),
					CommandHandler::Proxied {
						CommandIdentifier,
						SideCarIdentifier,
					},
				);
		}

		Ok(())
	}

	/// Unregisters a previously registered command.
	async fn UnregisterCommand(
		&self,

		_SideCarIdentifier:String,

		CommandIdentifier:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"commands",
			"[CommandProvider] Unregistering command '{}'",
			CommandIdentifier
		);

		#[cfg(feature = "ReactorRegistry")]
		{
			self.ApplicationState
				.Extension
				.Registry
				.UnregisterCommand(&CommandIdentifier)
				.await;
		}

		#[cfg(not(feature = "ReactorRegistry"))]
		{
			self.ApplicationState
				.Extension
				.Registry
				.CommandRegistry
				.remove(&CommandIdentifier);
		}

		Ok(())
	}

	/// Gets a list of all currently registered command IDs.
	async fn GetAllCommands(&self) -> Result<Vec<String>, Error_Common::ErrorCommon> {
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

/// Whether `CommandIdentifier` is a void command registered by VS Code's
/// renderer-side `CommandsRegistry` and should be forwarded fire-and-forget to
/// Sky's workbench command service over `sky://command/execute`.
fn IsRendererForwardedCommand(CommandIdentifier:&str) -> bool {
	CommandIdentifier.starts_with("workbench.action.")
		|| CommandIdentifier.starts_with("workbench.debug.")
		|| CommandIdentifier.starts_with("workbench.scm.")
		|| CommandIdentifier.starts_with("workbench.view.")
		|| CommandIdentifier.starts_with("editor.action.")
		|| CommandIdentifier.starts_with("vscode.diff")
		|| CommandIdentifier.starts_with("vscode.preview")
		|| CommandIdentifier.starts_with("vscode.openFolder")
		|| CommandIdentifier == "_setContext"
}

/// Whether `CommandIdentifier` is a renderer-registered command whose reply
/// carries data or completion the caller awaits, so it must go through the
/// awaited UI relay and return the renderer's result verbatim.
fn IsAwaitedRendererCommand(CommandIdentifier:&str) -> bool {
	CommandIdentifier.starts_with("_execute")
		|| matches!(
			CommandIdentifier,
			"_provideDocumentSemanticTokens"
				| "_provideDocumentSemanticTokensLegend"
				| "_provideDocumentRangeSemanticTokens"
				| "_provideDocumentRangeSemanticTokensLegend"
				| "_resolveNotebookContentProvider"
				| "_listExtensionPromptFiles"
				| "_revealTestInExplorer"
				| "testing.startContinuousRunFromExtension"
				| "testing.stopContinuousRunFromExtension"
				| "inlineChat.start"
		)
}

/// Runs one result-returning renderer command through the awaited UI relay and
/// returns the renderer's reply verbatim (never a fire-and-forget `null`).
#[Rail::when("Capability/CommandRelay")]
async fn RelayRendererCommand(
	CommandIdentifier:&str,

	Argument:Value,

	Relay:&dyn CommandRelay,
) -> Result<Value, Error_Common::ErrorCommon> {
	Relay
		.ExecuteAwait(CommandIdentifier, RelayArguments(Argument))
		.await
		.map_err(|Reason| {
			Error_Common::ErrorCommon::CommandExecution {
				CommandIdentifier:CommandIdentifier.to_string(),
				Reason,
			}
		})
}

use std::{future::Future, pin::Pin, sync::Arc};

use Common::{
	Command::{Executor, Executor::CommandExecutor as _},
	Error::Common as Error_Common,
	IPC::DTO::Target,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Runtime, WebviewWindow};
use Vine::Client;

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Helpers::{
		LookupCommandContributingExtension::Fn as LookupCommandContributingExtension,
		NativeArgument::Fn as NativeArgument,
		RelayArguments::Fn as RelayArguments,
	},
	Types::CommandHandler::TypesCommandHandler as CommandHandler,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
#[Rail::when("Capability/CommandRelay")]
use crate::Command::Relay::CommandRelay::RelayCommandRelay as CommandRelay;

/// Record the renderer-command forwarding outcome and turn a missing window or
/// failed emit into a structured `CommandExecution` error instead of
/// acknowledging success.
#[cfg(feature = "ReactorBestEffort")]
fn ForwardRendererCommand(
	CommandIdentifier:&str,

	EmitResult:Option<Result<(), String>>,
) -> Result<(), Error_Common::ErrorCommon> {
	const CHANNEL:&str = "sky://command/execute";

	match EmitResult {
		Some(Ok(())) => {
			Diagnostics::Shared().RecordDelivered();

			Ok(())
		},

		Some(Err(Error)) => {
			Diagnostics::Shared().RecordEmitFailed(
				CommandIdentifier,
				CHANNEL,
				&Error,
			);

			Err(Error_Common::ErrorCommon::CommandExecution {
				CommandIdentifier:CommandIdentifier.to_string(),

				Reason:format!(
					"Renderer command '{}' could not be forwarded on {}: {}",
					CommandIdentifier, CHANNEL, Error
				),
			})
		},

		None => {
			Diagnostics::Shared()
				.RecordWindowMissing(CommandIdentifier, CHANNEL);

			Err(Error_Common::ErrorCommon::CommandExecution {
				CommandIdentifier:CommandIdentifier.to_string(),

				Reason:format!(
					"Main window not found for renderer command '{}' \
					 forwarding on {}",
					CommandIdentifier, CHANNEL
				),
			})
		},
	}
}

/// Bounded accounting for renderer command forwarding under
/// `ReactorBestEffort`.
///
/// A forwarded command is a `Delivered` outcome; an emit error is `Failed`
/// with an `EmitFailed` gap; a missing main window is `Failed` with a
/// `WindowMissing` gap. The caller receives a structured error in both failure
/// cases. The gap ring is bounded and text fields are clipped.
#[cfg(feature = "ReactorBestEffort")]
pub mod Diagnostics {
	use std::sync::{Mutex, MutexGuard, OnceLock};

	use ::Hosted::Execution::BestEffort::{Metrics, Outcome};
	use ::Reactor::Ring;

	/// Maximum gap entries retained by the bounded ring.
	pub const GAP_CAPACITY:usize = 64;

	/// Maximum bytes retained for one clipped text field.
	pub const TEXT_LIMIT:usize = 160;

	/// Why a renderer-command forwarding gap was recorded.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum GapKind {
		/// `Window.emit("sky://command/execute", ..)` returned an error.
		EmitFailed,

		/// The `main` webview window was not found.
		WindowMissing,
	}

	impl GapKind {
		/// The lowercase label of this gap kind.
		pub const fn as_str(self) -> &'static str {
			match self {
				Self::EmitFailed => "emit-failed",

				Self::WindowMissing => "window-missing",
			}
		}
	}

	impl std::fmt::Display for GapKind {
		fn fmt(
			&self,

			Formatter:&mut std::fmt::Formatter<'_>,
		) -> std::fmt::Result {
			Formatter.write_str(self.as_str())
		}
	}

	/// One bounded renderer-command forwarding gap.
	#[derive(Debug, Clone, PartialEq, Eq)]
	pub struct Gap {
		/// Why forwarding failed.
		pub kind:GapKind,

		/// Command identifier that was not forwarded.
		pub command:String,

		/// Renderer channel the command targeted.
		pub channel:String,

		/// Human-readable detail (clipped).
		pub detail:String,

		/// Monotonic per-process gap sequence.
		pub sequence:u64,
	}

	/// Owned diagnostic snapshot of renderer command forwarding.
	#[derive(Debug, Clone, Default, PartialEq, Eq)]
	pub struct Snapshot {
		/// Typed outcome counters: `delivered` forwarded commands, `failed`
		/// commands that returned a structured error.
		pub metrics:Metrics,

		/// Gap entries evicted from the bounded ring.
		pub gaps_evicted:u64,

		/// Retained gaps, oldest-first.
		pub last_gaps:Vec<Gap>,
	}

	/// Locked counters and the bounded gap ring.
	struct State {
		metrics:Metrics,

		gaps:Ring<Gap>,

		gap_sequence:u64,
	}

	/// Process-wide or locally owned forwarding diagnostics.
	pub struct Recorder {
		state:Mutex<State>,
	}

	impl Recorder {
		/// Build empty diagnostics with the default bounded gap ring.
		pub fn New() -> Self {
			Self {
				state:Mutex::new(State {
					metrics:Metrics::new(),

					gaps:Ring::new(GAP_CAPACITY),

					gap_sequence:0,
				}),
			}
		}

		/// The process-wide diagnostics shared by every forwarded command.
		pub fn Shared() -> &'static Self {
			static SHARED:OnceLock<Recorder> = OnceLock::new();

			SHARED.get_or_init(Self::New)
		}

		/// Lock the state, recovering from a poisoned mutex without panicking.
		fn Lock(&self) -> MutexGuard<'_, State> {
			match self.state.lock() {
				Ok(Guard) => Guard,

				Err(Poisoned) => Poisoned.into_inner(),
			}
		}

		/// Count one command accepted by the renderer emit.
		pub fn RecordDelivered(&self) {
			let mut State = self.Lock();

			State.metrics.record(&Outcome::Delivered { value:() });
		}

		/// Count one emit error and record an `EmitFailed` gap.
		pub fn RecordEmitFailed(&self, Command:&str, Channel:&str, Error:&str) {
			let mut State = self.Lock();

			let ErrorText = Clip(Error, TEXT_LIMIT);

			State.metrics.record(&Outcome::<()>::Failed {
				error:ErrorText.clone(),

				attempts:1,
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			let _ = State.gaps.push(Gap {
				kind:GapKind::EmitFailed,

				command:Clip(Command, TEXT_LIMIT),

				channel:Clip(Channel, TEXT_LIMIT),

				detail:format!("renderer emit failed: {}", ErrorText),

				sequence:Sequence,
			});
		}

		/// Count one missing main window and record a `WindowMissing` gap.
		pub fn RecordWindowMissing(&self, Command:&str, Channel:&str) {
			let mut State = self.Lock();

			State.metrics.record(&Outcome::<()>::Failed {
				error:"main window not found".to_string(),

				attempts:1,
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			let _ = State.gaps.push(Gap {
				kind:GapKind::WindowMissing,

				command:Clip(Command, TEXT_LIMIT),

				channel:Clip(Channel, TEXT_LIMIT),

				detail:"main window not found; renderer command not forwarded"
					.to_string(),

				sequence:Sequence,
			});
		}

		/// Take an owned snapshot of counters and retained gaps.
		pub fn Snapshot(&self) -> Snapshot {
			let State = self.Lock();

			Snapshot {
				metrics:State.metrics,

				gaps_evicted:State.gaps.dropped(),

				last_gaps:State.gaps.iter().cloned().collect(),
			}
		}
	}

	impl Default for Recorder {
		fn default() -> Self { Self::New() }
	}

	/// Build empty forwarding diagnostics with the default bounded ring.
	pub fn New() -> Recorder { Recorder::New() }

	/// The process-wide forwarding diagnostics shared by every forwarded
	/// command.
	pub fn Shared() -> &'static Recorder { Recorder::Shared() }

	/// Take an owned snapshot of the process-wide forwarding diagnostics.
	pub fn Snapshot() -> Snapshot { Shared().Snapshot() }

	/// Clip `Value` to at most `Limit` bytes on a character boundary, appending
	/// an ellipsis when truncated.
	fn Clip(Value:&str, Limit:usize) -> String {
		if Value.len() <= Limit {
			return Value.to_string();
		}

		let mut End = Limit;

		while End > 0 && !Value.is_char_boundary(End) {
			End -= 1;
		}

		format!("{}…", &Value[..End])
	}
}

#[cfg(all(test, feature = "ReactorBestEffort"))]
mod Test {
	use Common::Error::Common as Error_Common;

	use super::{Diagnostics, ForwardRendererCommand};

	/// An emit failure must not be acknowledged as success: the caller gets a
	/// structured `CommandExecution` error, the failure is counted, and a gap
	/// with the command, channel and error text is retained.
	#[test]
	fn emit_failure_returns_structured_error_and_records_gap() {
		let Before = Diagnostics::Snapshot();

		let Command = "workbench.action.testEmitFailure";

		match ForwardRendererCommand(
			Command,
			Some(Err("renderer disconnected".to_string())),
		) {
			Err(Error_Common::ErrorCommon::CommandExecution {
				CommandIdentifier,
				Reason,
			}) => {
				assert_eq!(CommandIdentifier, Command);

				assert!(Reason.contains("renderer disconnected"));

				assert!(Reason.contains("sky://command/execute"));
			},

			_ => panic!("emit failure must return CommandExecution"),
		}

		let After = Diagnostics::Snapshot();

		assert!(After.metrics.failed >= Before.metrics.failed + 1);

		let Gap = After
			.last_gaps
			.iter()
			.find(|Gap| Gap.command == Command)
			.expect("emit failure gap recorded");

		assert_eq!(Gap.kind, Diagnostics::GapKind::EmitFailed);

		assert_eq!(Gap.channel, "sky://command/execute");

		assert!(Gap.detail.contains("renderer disconnected"));
	}

	/// A missing main window is also a structured error with a recorded
	/// `WindowMissing` gap, never a silent no-op acknowledged as success.
	#[test]
	fn missing_window_returns_structured_error_and_records_gap() {
		let Before = Diagnostics::Snapshot();

		let Command = "workbench.action.testWindowMissing";

		match ForwardRendererCommand(Command, None) {
			Err(Error_Common::ErrorCommon::CommandExecution {
				CommandIdentifier,
				Reason,
			}) => {
				assert_eq!(CommandIdentifier, Command);

				assert!(Reason.contains("Main window not found"));
			},

			_ => panic!("missing window must return CommandExecution"),
		}

		let After = Diagnostics::Snapshot();

		assert!(After.metrics.failed >= Before.metrics.failed + 1);

		assert_eq!(
			After
				.last_gaps
				.iter()
				.find(|Gap| Gap.command == Command)
				.expect("window missing gap recorded")
				.kind,
			Diagnostics::GapKind::WindowMissing
		);
	}

	/// A successful emit is a `Delivered` outcome and records no gap.
	#[test]
	fn successful_emit_records_delivered_without_gap() {
		let Before = Diagnostics::Snapshot();

		let Command = "workbench.action.testEmitSuccess";

		assert!(ForwardRendererCommand(Command, Some(Ok(()))).is_ok());

		let After = Diagnostics::Snapshot();

		assert!(After.metrics.delivered >= Before.metrics.delivered + 1);

		assert!(!After.last_gaps.iter().any(|Gap| Gap.command == Command));
	}

	/// The gap ring is bounded and evictions of gaps are counted.
	#[test]
	fn forwarding_gap_ring_is_bounded() {
		let Recorder = Diagnostics::New();

		let Extra = 9u64;

		for Index in 0..(Diagnostics::GAP_CAPACITY as u64 + Extra) {
			Recorder.RecordEmitFailed(
				&format!("workbench.action.test{Index}"),
				"sky://command/execute",
				"boom",
			);
		}

		let Snapshot = Recorder.Snapshot();

		assert_eq!(
			Snapshot.metrics.failed,
			Diagnostics::GAP_CAPACITY as u64 + Extra
		);

		assert_eq!(Snapshot.last_gaps.len(), Diagnostics::GAP_CAPACITY);

		assert_eq!(Snapshot.gaps_evicted, Extra);
	}
}

#[cfg(test)]
mod RendererCommandRoutingTest {
	use super::{IsAwaitedRendererCommand, IsRendererForwardedCommand};

	/// Void renderer commands stay on the fire-and-forget allowlist; commands
	/// that return data or completion (`vscode.execute*Provider`,
	/// semantic-token/notebook/prompt providers, test/inline-chat) must be
	/// routed through the awaited relay instead, and unrelated ids stay out of
	/// both.
	#[test]
	fn renderer_command_allowlists_split_void_and_result_commands() {
		for Command in [
			"_setContext",
			"workbench.action.files.save",
			"editor.action.formatDocument",
		] {
			assert!(
				IsRendererForwardedCommand(Command),
				"{Command} must be forwarded fire-and-forget"
			);

			assert!(
				!IsAwaitedRendererCommand(Command),
				"{Command} must not await a renderer reply"
			);
		}

		for Command in [
			"_executeHoverProvider",
			"_executeDefinitionProvider",
			"_executeCompletionItemProvider",
			"_executeCodeActionProvider",
			"_executeDocumentSymbolProvider",
			"_provideDocumentSemanticTokens",
			"_provideDocumentSemanticTokensLegend",
			"_provideDocumentRangeSemanticTokens",
			"_provideDocumentRangeSemanticTokensLegend",
			"_resolveNotebookContentProvider",
			"_listExtensionPromptFiles",
			"_revealTestInExplorer",
			"testing.startContinuousRunFromExtension",
			"testing.stopContinuousRunFromExtension",
			"inlineChat.start",
		] {
			assert!(
				IsAwaitedRendererCommand(Command),
				"{Command} must await the renderer reply"
			);

			assert!(
				!IsRendererForwardedCommand(Command),
				"{Command} must not be forwarded fire-and-forget"
			);
		}

		for Command in [
			"",
			"unknown.command",
			"getTelemetrySenderObject",
			"_typescript.configurePlugin",
		] {
			assert!(!IsRendererForwardedCommand(Command));

			assert!(!IsAwaitedRendererCommand(Command));
		}
	}
}

#[Rail::when("Capability/CommandRelay")]
#[cfg(test)]
mod RelayRendererCommandTest {
	use async_trait::async_trait;
	use serde_json::{Value, json};

	use super::RelayRendererCommand;
	use crate::Command::Relay::CommandRelay::RelayCommandRelay as CommandRelay;

	struct StubRelay;

	#[async_trait]
	impl CommandRelay for StubRelay {
		fn Execute(&self, _ID:&str, _Args:Value) -> Result<(), String> {
			Ok(())
		}

		async fn ExecuteAwait(
			&self,

			ID:&str,

			Args:Value,
		) -> Result<Value, String> {
			assert_eq!(ID, "_executeHoverProvider");

			assert_eq!(Args, json!([{ "uri": "file:///a.rs" }, { "line": 1 }]));

			Ok(json!([{ "contents": ["hover"] }]))
		}
	}

	/// A result-returning `_execute*` call must return the renderer's reply,
	/// not the fire-and-forget `null`.
	#[tokio::test]
	async fn execute_provider_returns_renderer_reply_instead_of_null() {
		let Reply = RelayRendererCommand(
			"_executeHoverProvider",
			json!([{ "uri": "file:///a.rs" }, { "line": 1 }]),
			&StubRelay,
		)
		.await
		.expect("relay reply");

		assert_eq!(Reply, json!([{ "contents": ["hover"] }]));

		assert!(!Reply.is_null());
	}
}
