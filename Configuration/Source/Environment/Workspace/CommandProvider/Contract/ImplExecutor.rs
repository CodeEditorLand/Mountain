//! # LibraryMountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor: executes a registered command by dispatching it to the appropriate handler

#[async_trait]
impl Executor::CommandExecutor for MountainEnvironment {
	/// Executes a registered command by dispatching it to the appropriate
	/// handler.
	#[Rail::gated]
	async fn ExecuteCommand(
		&self,

		CommandIdentifier: String,

		Argument: Value,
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
						Reason: Error,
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
				let ValidationArgument: &Value = Argument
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

				let RunTime: Arc<ApplicationRunTime> = self
					.ApplicationHandle
					.state::<Arc<ApplicationRunTime>>()
					.inner()
					.clone();

				let MainWindow = self
					.ApplicationHandle
					.get_webview_window("main")
					.ok_or_else(|| {
						Error_Common::ErrorCommon::UserInterfaceInteraction {
							Reason: "Main window not found for command \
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
						Reason: Error,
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
						Description: Error.to_string(),
					}
				})
			},

			None => {
				let Row = crate::Command::Registry::Contribution_Command_Of(
					&CommandIdentifier,
				);

				match Row.map(|Each| Each.Dispatch) {
					Some(ContributionCommandDispatch::Native) => {
						dev_log!(
							"commands",
							"error: [CommandProvider] Native route '{}' is not \
							 registered in this composition.",
							CommandIdentifier
						);

						Err(Error_Common::ErrorCommon::CommandExecution {
							CommandIdentifier,

							Reason: String::from(
								"native command route is unavailable in this composition",
							),
						})
					},

					Some(ContributionCommandDispatch::Relay) => {
						dev_log!(
							"commands",
							"error: [CommandProvider] Relay route '{}' is not \
							 registered in this composition.",
							CommandIdentifier
						);

						Err(Error_Common::ErrorCommon::CommandExecution {
							CommandIdentifier,

							Reason: String::from(
								"relay command route is unavailable in this composition",
							),
						})
					},

					Some(ContributionCommandDispatch::AwaitedRenderer) => {
						#[cfg(feature = "CommandRelay")]
						{
							return RelayRendererCommand(
								&CommandIdentifier,

								Argument,

								&crate::Command::Relay::SkyCommandRelay::RelaySkyCommandRelay::New(
									self.ApplicationHandle.clone(),
								),
							)
							.await;
						}

						#[cfg(not(feature = "CommandRelay"))]
						{
							let _ = Argument;

							Err(Error_Common::ErrorCommon::CommandExecution {
								CommandIdentifier,

								Reason: String::from(
									"renderer command requires the CommandRelay capability",
								),
							})
						}
					},

					Some(ContributionCommandDispatch::ForwardRenderer) => {
						ForwardToRenderer(self, &CommandIdentifier, Argument)
							.await
					},

					Some(ContributionCommandDispatch::ExtHostProxy) => {
						if Row.map(|Each| Each.Source)
							== Some(ContributionCommandSource::Extension)
						{
							ActivateExtensionForCommand(&CommandIdentifier)
								.await;
						}

						ProxyExtensionHostCommand(&CommandIdentifier, Argument)
							.await
					},

					Some(ContributionCommandDispatch::Disabled) => {
						let Reason = Row.map(|Each| Each.Reason).unwrap_or("");

						dev_log!(
							"commands",
							"error: [CommandProvider] Command '{}' is disabled: {}",
							CommandIdentifier,
							Reason
						);

						Err(Error_Common::ErrorCommon::CommandExecution {
							CommandIdentifier,

							Reason: format!("command is disabled: {}", Reason),
						})
					},

					Some(ContributionCommandDispatch::Discard) => {
						let Reason = Row.map(|Each| Each.Reason).unwrap_or("");

						dev_log!(
							"commands",
							"[CommandProvider] Command '{}' is a typed no-op: {}",
							CommandIdentifier,
							Reason
						);

						Store::Foundation::Discard::Ack_With::Fn::<
							Error_Common::ErrorCommon,

						>(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Environment:CommandProvider",
							),
						)
					},

					None => {
						// Unmapped runtime id: let the stock renderer decide
						// 1:1 (its CommandsRegistry returns the real result or
						// its command-not-found error), never a Mountain-only
						// silent fallback.
						#[cfg(feature = "CommandRelay")]
						{
							return RelayRendererCommand(
								&CommandIdentifier,

								Argument,

								&crate::Command::Relay::SkyCommandRelay::RelaySkyCommandRelay::New(
									self.ApplicationHandle.clone(),
								),
							)
							.await;
						}

						#[cfg(not(feature = "CommandRelay"))]
						{
							let _ = Argument;

							dev_log!(
								"commands",
								"error: [CommandProvider] Command '{}' is not in the \
								 dispatch table.",
								CommandIdentifier
							);

							Err(Error_Common::ErrorCommon::CommandNotFound {
								Identifier: CommandIdentifier,
							})
						}
					},
				}
			},
		}
	}

	/// Registers a command contributed by a sidecar process.
	async fn RegisterCommand(
		&self,

		SideCarIdentifier: String,

		CommandIdentifier: String,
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

		_SideCarIdentifier: String,

		CommandIdentifier: String,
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
	async fn GetAllCommands(
		&self,
	) -> Result<Vec<String>, Error_Common::ErrorCommon> {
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

/// Forwards one `ForwardRenderer` command to Sky's ICommandService over
/// `sky://command/execute` and acknowledges the caller without awaiting the
/// renderer result (the stock workbench command result is not returned for a
/// fire-and-forget row).
async fn ForwardToRenderer(
	Environment: &MountainEnvironment,

	CommandIdentifier: &str,

	Argument: Value,
) -> Result<Value, Error_Common::ErrorCommon> {
	let Payload = json!({
		"args": (if Argument.is_null() {
			json!([])
		} else if Argument.is_array() {
			Argument.clone()
		} else {
			json!([Argument])
		}),
		"id": CommandIdentifier
	});

	#[cfg(feature = "ReactorBestEffort")]
	{
		let EmitResult = Environment
			.ApplicationHandle
			.get_webview_window("main")
			.map(|Window| {
				Window
					.emit("sky://command/execute", Payload)
					.map_err(|Error| Error.to_string())
			});

		match ForwardRendererCommand(CommandIdentifier, EmitResult) {
			Ok(()) => {
				dev_log!(
					"commands",
					"[CommandProvider] Renderer command '{}' forwarded to Sky.",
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
					"warn: [CommandProvider] Renderer command '{}' could not be \
					 forwarded to Sky.",
					CommandIdentifier
				);

				return Err(Error);
			},
		}
	}

	#[cfg(not(feature = "ReactorBestEffort"))]
	{
		match Environment.ApplicationHandle.get_webview_window("main") {
			Some(Window) => {
				if let Err(Error) =
					Window.emit("sky://command/execute", Payload)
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
			"[CommandProvider] Renderer command '{}' forwarded to Sky.",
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
}

/// Activates the extension that contributes an extension command before the
/// command is proxied to the Cocoon extension host. Stock VS Code fires
/// `onCommand:<id>` when a command is not registered yet; the awaited
/// activation event resolves after the contributing extension registers it.
async fn ActivateExtensionForCommand(CommandIdentifier: &str) {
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
				"warn: [CommandProvider] onCommand:{} activation failed: {}",
				CommandIdentifier,
				Error
			);
		},

		Ok(_) => {},
	}
}

/// Proxies one `ExtHostProxy` command to Cocoon's `ExtHostCommands`
/// `$ExecuteContributedCommand` request with the same positional argument
/// array the extension host expects and a 30 s timeout.
async fn ProxyExtensionHostCommand(
	CommandIdentifier: &str,

	Argument: Value,
) -> Result<Value, Error_Common::ErrorCommon> {
	Client::Dispatch::SendRequest::Fn(
		&"cocoon-main".to_string(),
		format!(
			"{}$ExecuteContributedCommand",
			Target::Enum::ExtHostCommands.GetTargetPrefix()
		),
		json!([CommandIdentifier, Argument]),
		30_000,
	)
	.await
	.map_err(|Error| {
		Error_Common::ErrorCommon::IPCError { Description: Error.to_string() }
	})
}

/// Runs one result-returning renderer command through the awaited UI relay and
/// returns the renderer's reply verbatim (never a fire-and-forget `null`).
#[Rail::when("Capability/CommandRelay")]
async fn RelayRendererCommand(
	CommandIdentifier: &str,

	Argument: Value,

	Relay: &dyn CommandRelay,
) -> Result<Value, Error_Common::ErrorCommon> {
	Relay
		.ExecuteAwait(CommandIdentifier, RelayArguments(Argument))
		.await
		.map_err(|Reason| {
			Error_Common::ErrorCommon::CommandExecution {
				CommandIdentifier: CommandIdentifier.to_string(),
				Reason,
			}
		})
}

/// Record the renderer-command forwarding outcome and turn a missing window or
/// failed emit into a structured `CommandExecution` error instead of
/// acknowledging success.
#[cfg(feature = "ReactorBestEffort")]
fn ForwardRendererCommand(
	CommandIdentifier: &str,

	EmitResult: Option<Result<(), String>>,
) -> Result<(), Error_Common::ErrorCommon> {
	const CHANNEL: &str = "sky://command/execute";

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
				CommandIdentifier: CommandIdentifier.to_string(),

				Reason: format!(
					"Renderer command '{}' could not be forwarded on {}: {}",
					CommandIdentifier, CHANNEL, Error
				),
			})
		},

		None => {
			Diagnostics::Shared()
				.RecordWindowMissing(CommandIdentifier, CHANNEL);

			Err(Error_Common::ErrorCommon::CommandExecution {
				CommandIdentifier: CommandIdentifier.to_string(),

				Reason: format!(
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

	use ::Hosted::Execution::BestEffort::{Metrics::Metrics, Outcome::Outcome};
	use ::Reactor::Ring::Ring;

	/// Maximum gap entries retained by the bounded ring.
	pub const GAP_CAPACITY: usize = 64;

	/// Maximum bytes retained for one clipped text field.
	pub const TEXT_LIMIT: usize = 160;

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

			Formatter: &mut std::fmt::Formatter<'_>,
		) -> std::fmt::Result {
			Formatter.write_str(self.as_str())
		}
	}

	/// One bounded renderer-command forwarding gap.
	#[derive(Debug, Clone, PartialEq, Eq)]
	pub struct Gap {
		/// Why forwarding failed.
		pub kind: GapKind,

		/// Command identifier that was not forwarded.
		pub command: String,

		/// Renderer channel the command targeted.
		pub channel: String,

		/// Human-readable detail (clipped).
		pub detail: String,

		/// Monotonic per-process gap sequence.
		pub sequence: u64,
	}

	/// Owned diagnostic snapshot of renderer command forwarding.
	#[derive(Debug, Clone, Default, PartialEq, Eq)]
	pub struct Snapshot {
		/// Typed outcome counters: `delivered` forwarded commands, `failed`
		/// commands that returned a structured error.
		pub metrics: Metrics,

		/// Gap entries evicted from the bounded ring.
		pub gaps_evicted: u64,

		/// Retained gaps, oldest-first.
		pub last_gaps: Vec<Gap>,
	}

	/// Locked counters and the bounded gap ring.
	struct State {
		metrics: Metrics,

		gaps: Ring<Gap>,

		gap_sequence: u64,
	}

	/// Process-wide or locally owned forwarding diagnostics.
	pub struct Recorder {
		state: Mutex<State>,
	}

	impl Recorder {
		/// Build empty diagnostics with the default bounded gap ring.
		pub fn New() -> Self {
			Self {
				state: Mutex::new(State {
					metrics: Metrics::new(),

					gaps: Ring::new(GAP_CAPACITY),

					gap_sequence: 0,
				}),
			}
		}

		/// The process-wide diagnostics shared by every forwarded command.
		pub fn Shared() -> &'static Self {
			static SHARED: OnceLock<Recorder> = OnceLock::new();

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

			State.metrics.record(&Outcome::Delivered { value: () });
		}

		/// Count one emit error and record an `EmitFailed` gap.
		pub fn RecordEmitFailed(
			&self,

			Command: &str,

			Channel: &str,

			Error: &str,
		) {
			let mut State = self.Lock();

			let ErrorText = Clip(Error, TEXT_LIMIT);

			State.metrics.record(&Outcome::<()>::Failed {
				error: ErrorText.clone(),

				attempts: 1,
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			let _ = State.gaps.push(Gap {
				kind: GapKind::EmitFailed,

				command: Clip(Command, TEXT_LIMIT),

				channel: Clip(Channel, TEXT_LIMIT),

				detail: format!("renderer emit failed: {}", ErrorText),

				sequence: Sequence,
			});
		}

		/// Count one missing main window and record a `WindowMissing` gap.
		pub fn RecordWindowMissing(&self, Command: &str, Channel: &str) {
			let mut State = self.Lock();

			State.metrics.record(&Outcome::<()>::Failed {
				error: "main window not found".to_string(),

				attempts: 1,
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			let _ = State.gaps.push(Gap {
				kind: GapKind::WindowMissing,

				command: Clip(Command, TEXT_LIMIT),

				channel: Clip(Channel, TEXT_LIMIT),

				detail: "main window not found; renderer command not forwarded"
					.to_string(),

				sequence: Sequence,
			});
		}

		/// Take an owned snapshot of counters and retained gaps.
		pub fn Snapshot(&self) -> Snapshot {
			let State = self.Lock();

			Snapshot {
				metrics: State.metrics,

				gaps_evicted: State.gaps.dropped(),

				last_gaps: State.gaps.iter().cloned().collect(),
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
	fn Clip(Value: &str, Limit: usize) -> String {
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
mod CommandDispatchTableTest {
	use crate::Command::Registry::{
		Contribution_Command_Of,
		ContributionCommandDispatch,
		ContributionCommandOwner,
		ContributionCommandSource,
	};

	/// The generated dispatch table classifies stock workbench, route, relay,
	/// ext-host API and API-target commands without a hand list: the old
	/// prefix/awaited allowlists are gone and every shape resolves from typed
	/// rows.
	#[test]
	fn generated_dispatch_table_classifies_every_command_shape() {
		let Row = |ID: &str| {
			Contribution_Command_Of(ID)
				.unwrap_or_else(|| panic!("missing dispatch row {ID}"))
		};

		assert_eq!(
			Row("workbench.action.files.save").Dispatch,
			ContributionCommandDispatch::Native
		);

		assert_eq!(
			Row("editor.action.formatDocument").Dispatch,
			ContributionCommandDispatch::Native
		);

		assert_eq!(
			Row("vscode.open").Dispatch,
			ContributionCommandDispatch::Native
		);

		assert_eq!(
			Row("workbench.action.closeActiveEditor").Dispatch,
			ContributionCommandDispatch::Relay
		);

		assert_eq!(
			Row("workbench.action.closeActiveEditor").Owner,
			ContributionCommandOwner::StockRenderer
		);

		assert_eq!(
			Row("_workbench.open").Dispatch,
			ContributionCommandDispatch::Relay
		);

		assert_eq!(Row("_workbench.open").Handler_Key, "Relay");

		assert_eq!(
			Row("_executeHoverProvider").Dispatch,
			ContributionCommandDispatch::AwaitedRenderer
		);

		assert_eq!(
			Row("_setContext").Dispatch,
			ContributionCommandDispatch::AwaitedRenderer
		);

		assert_eq!(
			Row("vscode.executeHoverProvider").Dispatch,
			ContributionCommandDispatch::ExtHostProxy
		);

		assert_eq!(
			Row("vscode.executeHoverProvider").Source,
			ContributionCommandSource::ExtHostAPI
		);

		assert_eq!(
			Row("vscode.diff").Dispatch,
			ContributionCommandDispatch::ExtHostProxy
		);

		assert_eq!(
			Row("workbench.extensions.action.copyExtensionId").Dispatch,
			ContributionCommandDispatch::ForwardRenderer
		);

		assert_eq!(
			Row("workbench.files.action.closeGroup").Dispatch,
			ContributionCommandDispatch::ForwardRenderer
		);

		assert_eq!(
			Row("keybindings.editor.addKeybinding").Dispatch,
			ContributionCommandDispatch::ForwardRenderer
		);

		assert_eq!(
			Row("notebook.cell.changeLanguage").Dispatch,
			ContributionCommandDispatch::ForwardRenderer
		);

		assert_eq!(
			Row("workbench.action.showCommands").Dispatch,
			ContributionCommandDispatch::ForwardRenderer
		);
	}

	/// The dispatch table never carries a silent no-op: a Discard or Disabled
	/// row needs a typed reason, and a Native or Relay row needs a handler key.
	#[test]
	fn generated_dispatch_table_has_no_silent_noop_rows() {
		for Row in crate::Command::Registry::CONTRIBUTION_COMMANDS {
			if Row.Dispatch == ContributionCommandDispatch::Discard
				|| Row.Dispatch == ContributionCommandDispatch::Disabled
			{
				assert!(
					!Row.Reason.is_empty(),
					"{} row {} needs a typed reason",
					Row.Dispatch.As_Str(),
					Row.ID
				);
			}

			if Row.Dispatch == ContributionCommandDispatch::Native
				|| Row.Dispatch == ContributionCommandDispatch::Relay
			{
				assert!(
					!Row.Handler_Key.is_empty(),
					"{} row {} needs a handler key",
					Row.Dispatch.As_Str(),
					Row.ID
				);
			}
		}
	}

	/// Manifest-contributed extension commands proxy to the extension host;
	/// upstream workbench commands relay through the stock renderer.
	#[test]
	fn manifest_commands_proxy_to_the_extension_host() {
		let Row = Contribution_Command_Of("git.commit")
			.expect("git.commit dispatch row");

		assert_eq!(Row.Source, ContributionCommandSource::Extension);

		assert_eq!(Row.Owner, ContributionCommandOwner::ExtHost);

		assert_eq!(Row.Dispatch, ContributionCommandDispatch::ExtHostProxy);

		assert_eq!(
			Row.Reply,
			crate::Command::Registry::ContributionCommandReply::Reply
		);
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
		fn Execute(&self, _ID: &str, _Args: Value) -> Result<(), String> {
			Ok(())
		}

		async fn ExecuteAwait(
			&self,

			ID: &str,

			Args: Value,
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

use std::{future::Future, pin::Pin, sync::Arc};

use Common::{
	Command::{Executor, Executor::CommandExecutor as _},
	Error::Common as Error_Common,
	IPC::DTO::Target,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager, Runtime, WebviewWindow};
use Vine::Client;

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Helpers::{
		NativeArgument::Fn as NativeArgument,
		RelayArguments::Fn as RelayArguments,
	},
	Types::CommandHandler::TypesCommandHandler as CommandHandler,
};
use crate::{
	Command::Registry::{
		ContributionCommandDispatch,
		ContributionCommandSource,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
#[Rail::when("Capability/CommandRelay")]
use crate::Command::Relay::CommandRelay::RelayCommandRelay as CommandRelay;
