//! # LibraryMountain::ProcessManagement::GroveManagement::Launch::LaunchAndManageGroveSideCar::Fn: launch and wire Grove

/// Launches the Grove sidecar, forwards its IO and starts health monitoring
/// and supervisor respawn wiring.
///
/// # Errors
///
/// Returns `FileSystemNotFound` when the Grove binary is missing and
/// `IPCError` when the Grove process cannot be spawned.
pub(crate) async fn Fn(
	ApplicationHandle: tauri::AppHandle,

	Environment: std::sync::Arc<
		crate::Environment::MountainEnvironment::MountainEnvironment,
	>,
) -> Result<(), Error_Common::ErrorCommon> {
	Hosted::Platform::Process::Ownership::Install_Exit_Hook::Fn();

	let GroveBinary = super::super::ResolveGroveBinary::Fn(&ApplicationHandle);

	// Release the previous extension-host session scope before spawning the
	// next generation: file-system providers, reserved subscriptions,
	// shared-storage watches, sync keys and ext-host terminal ownership.
	crate::ProcessManagement::Sidecar::Release_Session_Scope::Fn();

	// A fresh extension host owns no language providers or provider handles
	// yet: drop the dead host's provider registrations and handle counter
	// before spawning.
	#[cfg(not(feature = "ReactorExtensionState"))]
	let _ = Environment.ApplicationState.Extension.ProviderRegistration.Clear();

	#[cfg(feature = "ReactorExtensionState")]
	let _ = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.Clear()
		.await;

	#[cfg(not(feature = "ReactorRegistry"))]
	Environment.ApplicationState.Extension.Registry.ResetProviderHandle();

	#[cfg(feature = "ReactorRegistry")]
	Environment.ApplicationState.Extension.Registry.ResetProviderHandle().await;

	crate::dev_log!(
		"grove",
		"[GroveManagement] Cleared extension file-system provider registry for fresh Grove"
	);

	crate::dev_log!(
		"grove",
		"[GroveManagement] Cleared reserved subscription registry for fresh Grove"
	);

	let ScanPaths =
		Environment.ApplicationState.Extension.Registry.GetExtensionScanPaths();

	let mut GroveEnvironment =
		super::super::BuildGroveEnvironment::Fn(&ApplicationHandle, &ScanPaths);

	GroveEnvironment.insert(
		"LAND_GROVE_BINARY".to_string(),
		GroveBinary.Path.to_string_lossy().to_string(),
	);

	let mut Command =
		Hosted::Process::Specification::Specification::New(&GroveBinary.Path);

	Command.Arguments = vec![
		crate::ProcessManagement::GroveManagement::Contract::GroveHostVerb.to_string(),

		"--ListenAddress".to_string(),

		crate::ProcessManagement::GroveManagement::Contract::GroveListenAddress
			.to_string(),

		"--gRPCAddress".to_string(),

		format!(
			"http://127.0.0.1:{}",

			crate::ProcessManagement::GroveManagement::Contract::MountainGRPCPort
		),

		"--Transport".to_string(),

		"grpc".to_string(),

		"--Wasi".to_string(),

		"--MemoryLimitMb".to_string(),

		"512".to_string(),

		"--MaxExecutionTimeMs".to_string(),

		"30000".to_string(),
	];

	Command.ClearEnvironment = true;

	Command.Environment = GroveEnvironment.into_iter().collect();

	Command.Stdin = Hosted::Process::Stdin::Stdin::Piped;

	Command.KillGrace = std::time::Duration::from_millis(500);

	super::super::SweepStaleGrove::Fn(
		crate::ProcessManagement::GroveManagement::Contract::GrovegRPCPort,
		&GroveBinary.Path,
		&GroveBinary.Path,
	);

	let Log_Forwarder = std::sync::Arc::new(std::sync::Mutex::new(
		super::super::ForwardGroveLogs::LaunchForwardGroveLogs::New(),
	));

	let Event_Sink: Hosted::Platform::Process::Supervisor::Supervisor_Event::Event_Sink = {
		let Log_Forwarder = std::sync::Arc::clone(&Log_Forwarder);

		std::sync::Arc::new(move |Event| {
			use crate::{
				IPC::Common::HealthStatus::HealthIssue::HealthStatusHealthIssue as HealthIssue,
				ProcessManagement::GroveManagement::State::GroveHealth,
			};

			use Hosted::Platform::Process::Supervisor::Supervisor_Event::Supervisor_Event;

			match Event {
				Supervisor_Event::Spawned { PID, Lease_Attached, .. } => {
					if Lease_Attached {
						crate::dev_log!(
							"grove",
							"[GroveManagement] Grove PID {} is owned by the shared process lease",
							PID
						);
					}

					crate::dev_log!(
						"grove",
						"[GroveManagement] Grove process spawned [PID: {}]",
						PID
					);

					crate::dev_log!("grove", "spawned PID={}", PID);
				},

				Supervisor_Event::Lease_Failed { PID, Message, .. } => {
					crate::dev_log!(
						"grove",
						"warn: [GroveManagement] failed to attach a kill-on-close lease to Grove PID {}: {}; hard kill falls back to tree termination",
						PID,
						Message
					);
				},

				Supervisor_Event::Log(Record) => {
					Log_Forwarder
						.lock()
						.unwrap_or_else(|Poisoned| Poisoned.into_inner())
						.Fn(&Record);
				},

				Supervisor_Event::Exited { PID, ExitCode, Elapsed, .. } => {
					crate::Environment::Transport::StorageProvider::WatchExtensionStorage::Clear();

					crate::Environment::Transport::StorageProvider::Sync::ClearSyncKeys::Fn();

					crate::Environment::Runtime::TerminalProvider::Extensions::ClearExtHostTerminals::Fn();

					let Exit_Code = ExitCode.unwrap_or(-1);

					crate::dev_log!(
						"grove",
						"warn: [GroveHealth] Grove process crashed [PID: {}] [Exit Code: {}] [Uptime: {}s]",
						PID,
						Exit_Code,
						Elapsed.as_secs()
					);

					let mut Health = GroveHealth::Const
						.lock()
						.unwrap_or_else(|Poisoned| Poisoned.into_inner());

					Health.AddIssue(HealthIssue::Custom(format!(
						"ProcessCrashed (Exit code: {})",
						Exit_Code
					)));

					crate::dev_log!(
						"grove",
						"warn: [GroveHealth] Health score: {}",
						Health.HealthScore
					);
				},

				Supervisor_Event::Restart_Scheduled { Attempt, Delay, .. } => {
					crate::dev_log!(
						"grove",
						"[GroveHealth] Scheduling restart attempt {} in {}s",
						Attempt,
						Delay.as_secs()
					);
				},

				Supervisor_Event::Restart_Refused { Reason, .. } => {
					use Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Refusal;

					match Reason {
						Restart_Refusal::Suppressed => crate::dev_log!(
							"grove",
							"[GroveHealth] Restart suppressed for deliberate shutdown/close"
						),

						Restart_Refusal::Exhausted => crate::dev_log!(
							"grove",
							"error: [GroveHealth] Max restarts ({}) reached; not restarting",
							Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn("grove")
								.map(|Snapshot| Snapshot.Restart_Attempts)
								.unwrap_or(0)
						),

						Restart_Refusal::Policy_Never => {},
					}
				},

				Supervisor_Event::Respawn_Started { Delay, .. } => {
					crate::dev_log!(
						"grove",
						"[GroveManagement] Restart handler: restarting Grove (after {}s backoff)",
						Delay.as_secs()
					);
				},

				Supervisor_Event::Respawn_Settled { Success, Message, .. } => {
					if Success {
						crate::dev_log!(
							"grove",
							"[GroveManagement] Restart handler: Grove restarted"
						);
					} else {
						crate::dev_log!(
							"grove",
							"error: [GroveManagement] Restart failed: {}",
							Message
						);
					}
				},

				Supervisor_Event::Respawn_Skipped { Reason, .. } => {
					use Hosted::Platform::Process::Supervisor::Respawn::Respawn_Skip;

					match Reason {
						Respawn_Skip::Suppressed => crate::dev_log!(
							"grove",
							"[GroveManagement] Restart skipped: suppressed"
						),

						Respawn_Skip::Running => crate::dev_log!(
							"grove",
							"[GroveManagement] Restart skipped: child already running"
						),

						Respawn_Skip::In_Progress => crate::dev_log!(
							"grove",
							"[GroveManagement] Restart skipped: another restart in progress"
						),
					}
				},

				Supervisor_Event::Stopped { .. } => {},

				Supervisor_Event::Failed { Message, .. } => {
					crate::dev_log!(
						"grove",
						"warn: [GroveHealth] Error checking process status: {}",
						Message
					);

					let mut Health = GroveHealth::Const
						.lock()
						.unwrap_or_else(|Poisoned| Poisoned.into_inner());

					Health.AddIssue(HealthIssue::Custom(format!(
						"ProcessCheckError: {}",
						Message
					)));
				},

				_ => {},
			}
		})
	};

	let Specification = Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification::New("grove", Command)
		.With_Shutdown_Order(20)
		.With_Lease_Grace(std::time::Duration::from_millis(500))
		.With_Restart(
			Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Policy::Backoff {
				Initial: std::time::Duration::from_secs(1),

				Maximum: std::time::Duration::from_secs(16),

				Maximum_Attempts:
					crate::ProcessManagement::GroveManagement::Contract::MaxRestartAttempts,

				Quiet_Window: std::time::Duration::from_secs(
					crate::ProcessManagement::GroveManagement::Contract::RestartWindowSeconds,
				),

				Reset_On_Start: true,
			},
		)
		.With_Respawn(std::sync::Arc::new({
			let RespawnHandle = std::sync::Mutex::new(ApplicationHandle.clone());

			let RespawnEnvironment = std::sync::Arc::clone(&Environment);

			move || -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>>>> {
				let Handle = RespawnHandle
					.lock()
					.unwrap_or_else(|Poisoned| Poisoned.into_inner())
					.clone();

				Box::pin(
					super::super::LaunchAndManageGroveSideCar::Fn::Fn(
						Handle,

						RespawnEnvironment.clone(),
					)
					.map_err(|Error| Error.to_string()),
				)
			}
		}))
		.With_Event_Sink(Event_Sink);

	let Handle = match Hosted::Platform::Process::Supervisor::Runtime::Start::Fn(
		Specification,
	)
	.await
	{
		Ok(Handle) => Handle,

		Err(Error) => {
			return Err(Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Failed to spawn Grove with binary={} (source={}): {}. Override with PICK=/absolute/path or build Grove.",
					GroveBinary.Path.display(),
					GroveBinary.Source.AsLabel(),
					Error
				),
			});
		},
	};

	let _ProcessID = Handle.PID().unwrap_or(0);

	crate::dev_log!(
		"grove",
		"[GroveManagement] Grove WASM extension host shim spawned for {}; self-handshaking over gRPC",
		crate::Relay::Target::Const.to_string()
	);

	{
		let mut Health = GroveHealth::Const
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		Health.ClearIssues();

		crate::dev_log!(
			"grove",
			"[GroveManagement] Health monitor reset to active state"
		);
	}

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		crate::ProcessManagement::Sidecar::Health_Tick::Fn(
			crate::ProcessManagement::Sidecar::Kind::Kind::Grove,
		),
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	crate::dev_log!(
		"grove",
		"[GroveManagement] Background health monitoring started"
	);

	let GroveAddress = format!(
		"http://127.0.0.1:{}",
		crate::ProcessManagement::GroveManagement::Contract::GrovegRPCPort
	);

	let TelemetryInit = crate::Environment::MountainEnvironment::EnvironmentProvider::Configuration::TelemetryInitPayload::Fn(&Environment);

	let LanguageEnvironment = std::sync::Arc::clone(&Environment);

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,

		async move {
			match Vine::Client::Connection::ConnectToSideCar::Fn(
				"grove-main".to_string(),

				GroveAddress.clone(),
			)
			.await
			{
				Ok(()) => {
					crate::dev_log!(
						"grove",
						"[GroveManagement] Grove gRPC connection established at {}",
						GroveAddress
					);

					LanguageEnvironment.NotifyLanguageIDs().await;

					let _ = Vine::Client::Dispatch::SendNotification::Fn(
						"grove-main".to_string(),

						"ExtHostTelemetry$initializeTelemetryLevel".to_string(),

						TelemetryInit,
					)
					.await;
				},

				Err(Error) => {
					crate::dev_log!(
						"grove",
						"warn: [GroveManagement] Grove spawned but gRPC connect failed ({}); workbench continues in degraded mode",
						Error
					);
				},
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	Ok(())
}

use Common::Error::Common as Error_Common;

use crate::ProcessManagement::GroveManagement::State::GroveHealth;