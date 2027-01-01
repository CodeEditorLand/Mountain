//! # LibraryMountain::ProcessManagement::GroveManagement::Launch::LaunchAndManageGroveSideCar: launch and wire Grove
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle, Environment: Arc<MountainEnvironment>)
///   -> Result<(), Error_Common::Enum>`: resolves the binary, sweeps stale
///   Grove processes against the resolved binary through
///   `Hosted::Platform::Process::Sweep_Listener`, spawns the sidecar
///   through the shared `Hosted::Platform::Process::Supervisor` with a
///   declarative `ChildSpecification` named `"grove"` (owned lease, shutdown
///   order 20, `Immediate` readiness, bounded exponential restart policy 1 s ->
///   16 s with `MaxRestartAttempts` and `RestartWindowSeconds`, correlated
///   event/log sink), resets the health monitor, wires the restart handler and
///   spawns the health monitor task.
//! - `MUST` install the shared exit hook before spawning so a later panic or
///   exit releases every owned lease, and the supervisor `MUST` attach the
///   lease immediately after spawn (in its spawn observer, before any IO
///   forwarding or await) so descendants created by the sidecar stay inside the
///   Windows job object; a failed attachment is logged through the
///   `Lease_Failed` event and the hard-kill tree fallback still applies.
//! - `MUST` clear the extension file-system provider registry
///   (`Environment::FileSystemProvider::Registry::Lookup::Clear::Fn`) and the
///   reserved subscription registry
///   (`Environment::MountainEnvironment::SubscriptionProvider::ClearAll::Fn`)
///   before spawning so a restarted or reloaded extension host starts with no
///   stale scheme entries or listener handles.
//! - `MUST` also clear the shared extension-storage watch registry
///   (`Environment::Transport::StorageProvider::WatchExtensionStorage::Clear`)
///   and the extension sync-key registry
///   (`Environment::Transport::StorageProvider::Sync::ClearSyncKeys::Fn`)
///   before spawning so the fresh host starts with no watched extension ids or
///   sync keys recorded by the previous host.
//! - `MUST` also clear the ext-host terminal ownership map
///   (`Environment::Runtime::TerminalProvider::Extensions::ClearExtHostTerminals::Fn`),
///   every registered language provider
///   (`ApplicationState::State::ExtensionState::ProviderRegistration::Clear`)
///   and reset the provider-handle counter
///   (`ApplicationState::State::ExtensionState::ExtensionRegistry::ResetProviderHandle`)
///   before spawning, so the fresh host owns no terminal mapping, provider
///   registration or handle left by the previous host.
//! - The correlated sink mirrors the historical process state: `Spawned` stores
///   the mirrored `GrovePID` and logs the spawn/lease lines, `Exited` calls
///   `Record_Exit`, clears the extension-storage watch and sync-key registries,
///   logs the crash line, clears `GrovePID`, adds the `ProcessCrashed` health
///   issue and logs the health score, while `Restart_Scheduled` forwards the
///   delay to the restart worker and logs the scheduling line, and
///   `Restart_Refused` logs suppression/exhaustion.
//! - Spawns a detached task that calls the Grove gRPC client connection,
///   letting the client own the retry/backoff loop until Grove binds; a failure
///   is logged as degraded via `dev_log`. Once connected, the task pushes the
///   real language registry through `LanguageFeatureProvider::NotifyLanguageIDs`
///   (`$acceptLanguageIds`) so the ext host's `vscode.languages.getLanguages()`
///   is not empty; because the gRPC listener accepts before the vanilla ext host
///   handshake installs the reverse bridge, the idempotent push is repeated across
///   a short handshake window.
//! - Refuses a missing binary with `FileSystemNotFound` and spawn failures with
///   `IPCError` naming the resolved binary path and source (mechanism:
///   `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not await the Grove gRPC connection or send the legacy init
///   handshake; the sidecar self-handshakes over its protocol.
//! - Does not gate the connect on the route record; the caller
///   (`InitializeGrove` / the `ExtensionHostGrove` feature) owns whether
///   Grove runs.
//! - Does not await the health monitor task or guarantee restarts on failure;
///   the supervisor's restart policy and the restart handler own respawn. A
///   respawn rebuilds the full specification through this function so the
///   environment, init data file and stale sweep are refreshed every attempt.

/// Launches the Grove sidecar, forwards its IO and starts health monitoring
/// and restart wiring.
///
/// # Errors
///
/// Returns `FileSystemNotFound` when the Grove binary is missing and
/// `IPCError` when the Grove process cannot be spawned.
pub(crate) async fn Fn(
    ApplicationHandle: tauri::AppHandle,

    Environment: std::sync::Arc<crate::Environment::MountainEnvironment::MountainEnvironment>,
) -> Result<(), crate::Environment::Common::Error::Common::ErrorCommon> {

    crate::Hosted::Platform::Process::Install_Exit_Hook();

    let GroveBinary = super::ResolveGroveBinary::Fn(&ApplicationHandle);

    // Release the previous extension-host session scope before spawning the
    // next generation: file-system providers, reserved subscriptions,
    // shared-storage watches, sync keys and ext-host terminal ownership. The
    // same phase action is ordered by `RunTime::Lifecycle`.
    super::super::Lifecycle::ReleaseSessionScope::Fn();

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

    // Get extension scan paths
    let ScanPaths = Environment.ApplicationState.Extension.Registry.GetExtensionScanPaths();

    let mut GroveEnvironment = super::BuildGroveEnvironment::Fn(&ApplicationHandle, &ScanPaths);

    // Add the Grove binary path to environment
    GroveEnvironment.insert(
        "LAND_GROVE_BINARY".to_string(),

        GroveBinary.Path.to_string_lossy().to_string(),
    );

    // Grove binary args: run in Host mode with gRPC
    let mut Command = crate::Hosted::Process::Specification::New(&GroveBinary.Path);

    Command.Arguments = vec![
        crate::ProcessManagement::GroveManagement::Contract::GroveHostVerb.to_string(),

        "--ListenAddress".to_string(),

        crate::ProcessManagement::GroveManagement::Contract::GroveListenAddress.to_string(),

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

    // Piped but idle stdin
    Command.Stdin = crate::Hosted::Process::Stdin::Piped;

    Command.KillGrace = std::time::Duration::from_millis(500);

    // Sweep stale Grove processes holding the gRPC port before spawning
    super::SweepStaleGrove::Fn(
        crate::ProcessManagement::GroveManagement::Contract::GrovegRPCPort,

        &GroveBinary.Path,

        &GroveBinary.Path,
    );

    let Log_Forwarder = std::sync::Arc::new(std::sync::Mutex::new(
        super::ForwardGroveLogs::LaunchForwardGroveLogs::New(),
    ));

    let Restart_Tx = super::SpawnRestartHandler::Fn(&ApplicationHandle, &Environment).await;

    let Event_Sink: crate::Hosted::Platform::Process::Supervisor::Event_Sink = {
        let Log_Forwarder = std::sync::Arc::clone(&Log_Forwarder);

        let Restart_Tx = Restart_Tx.clone();

        std::sync::Arc::new(move |Event| {
            use crate::Hosted::Platform::Process::Supervisor::Supervisor_Event;

            use crate::{
                IPC::Common::HealthStatus::HealthIssue::HealthStatusHealthIssue as HealthIssue,
                ProcessManagement::GroveManagement::State::{
                    GroveHealth,
                    GrovePID,
                    Record_Exit,
                },
            };

            match Event {
                Supervisor_Event::Spawned { PID, Lease_Attached, .. } => {
                    if Lease_Attached {
                        crate::dev_log!(
                            "grove",

                            "[GroveManagement] Grove PID {} is owned by the shared process lease",

                            PID
                        );
                    }

                    GrovePID::Const.store(PID, std::sync::atomic::Ordering::Relaxed);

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
                    Record_Exit::Fn(ExitCode, None);

                    // The exited extension host owned every watched
                    // shared-storage extension and every registered sync key;
                    // drop them as soon as the exit is observed, before any
                    // restart is scheduled.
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

                    GrovePID::Const.store(0, std::sync::atomic::Ordering::Relaxed);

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

                Supervisor_Event::Restart_Scheduled {
                    Attempt, Delay, ..
                } => {
                    let BackoffSecs = Delay.as_secs();

                    if let Err(Error) = Restart_Tx.try_send(BackoffSecs) {
                        crate::dev_log!(
                            "grove",

                            "warn: [GroveHealth] Failed to schedule restart: {:?}",

                            Error
                        );
                    }

                    crate::dev_log!(
                        "grove",

                        "[GroveHealth] Scheduling restart attempt {} in {}s",

                        Attempt,

                        BackoffSecs
                    );
                },

                Supervisor_Event::Restart_Refused { Reason, .. } => {
                    use crate::Hosted::Platform::Process::Supervisor::Restart_Refusal;

                    match Reason {
                        Restart_Refusal::Suppressed => {
                            crate::dev_log!(
                                "grove",

                                "[GroveHealth] Restart suppressed for deliberate shutdown/close"
                            );
                        },

                        Restart_Refusal::Exhausted => {
                            crate::dev_log!(
                                "grove",

                                "error: [GroveHealth] Max restarts ({}) reached; not restarting",

                                crate::Hosted::Platform::Process::Supervisor::Snapshot("grove")
                                    .map(|Snapshot| Snapshot.Restart_Attempts)
                                    .unwrap_or(0)
                            );
                        },

                        Restart_Refusal::Policy_Never => {},
                    }
                },

                Supervisor_Event::Stopped { .. } => {
                    GrovePID::Const.store(0, std::sync::atomic::Ordering::Relaxed);
                },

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

    let Specification = crate::Hosted::Platform::Process::Supervisor::ChildSpecification::New(
        "grove", Command,
    )
    .With_Shutdown_Order(20)
    .With_Lease_Grace(std::time::Duration::from_millis(500))
    .With_Restart(
        crate::Hosted::Platform::Process::Supervisor::Restart_Policy::Backoff {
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
    .With_Event_Sink(Event_Sink);

    let Handle = match crate::Hosted::Platform::Process::Supervisor::Start(Specification).await {
        Ok(Handle) => Handle,

        Err(Error) => {
            return Err(crate::Environment::Common::Error::Common::ErrorCommon::IPCError {
                Description: format!(
                    "Failed to spawn Grove with binary={} (source={}): {}. Override with PICK=/absolute/path or build Grove.",

                    GroveBinary.Path.display(),

                    GroveBinary.Source.AsLabel(),

                    Error
                ),
            });
        },
    };

    let ProcessID = Handle.PID().unwrap_or(0);

    // The sidecar hosts the Grove WASM extension host and drives its own
    // gRPC handshake; the client connect runs in a detached task below.
    crate::dev_log!(
        "grove",

        "[GroveManagement] Grove WASM extension host shim spawned for {}; self-handshaking over gRPC",

        crate::Relay::Target::Const.to_string()
    );

    // Reset health monitor after a successful spawn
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

    // Start background health monitoring. Exit detection, crash recording and
    // restart scheduling are owned by the supervisor actor and the event sink
    // installed above.
    crate::Hosted::Execution::Spawn::Owned(
        crate::Hosted::Execution::Lane::ExecutionLane::Background,

        super::super::Health::MonitorGroveHealthTask::Fn::Fn(),
    ).expect("Hosted::Execution spawn requires a Tokio runtime");

    crate::dev_log!(
        "grove",

        "[GroveManagement] Background health monitoring started"
    );

    // Connect the Grove gRPC client so it can communicate with the Grove host.
    // This runs in a detached task so the caller and UI are non-blocking.
    let GroveAddress = format!(
        "http://127.0.0.1:{}",

        crate::ProcessManagement::GroveManagement::Contract::GrovegRPCPort
    );

    // Capture the configured telemetry level before the spawned connect task
    let TelemetryInit = crate::Environment::MountainEnvironment::EnvironmentProvider::Configuration::TelemetryInitPayload::Fn(&Environment);

    let LanguageEnvironment = std::sync::Arc::clone(&Environment);

    crate::Hosted::Execution::Spawn::Owned(
        crate::Hosted::Execution::Lane::ExecutionLane::Background,

        async move {
            match crate::Vine::Client::Connection::ConnectToSideCar::Fn(
                "grove-main".to_string(),

                GroveAddress.clone(),
            ).await {
                Ok(()) => {
                    crate::dev_log!("grove", "[GroveManagement] Grove gRPC connection established at {}", GroveAddress);

                    // Push language IDs and telemetry like Cocoon does
                    LanguageEnvironment.NotifyLanguageIDs().await;

                    let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
                        "grove-main".to_string(),

                        "ExtHostTelemetry$initializeTelemetryLevel".to_string(),

                        TelemetryInit,
                    ).await;
                }

                Err(Error) => {
                    crate::dev_log!("grove", "warn: [GroveManagement] Grove spawned but gRPC connect failed ({}); workbench continues in degraded mode", Error);
                }
            }
        },
    ).expect("Hosted::Execution spawn requires a Tokio runtime");

    Ok(())
}

use std::{sync::Arc, time::Duration};

use tauri::AppHandle;

use crate::{
    Environment::MountainEnvironment::MountainEnvironment,
    dev_log,
};
