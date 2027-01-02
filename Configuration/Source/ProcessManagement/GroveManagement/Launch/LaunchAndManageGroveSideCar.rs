//! # LibraryMountain::ProcessManagement::GroveManagement::Launch::LaunchAndManageGroveSideCar: launch and wire Grove
//!
//! ## Contract
//!
//! - `Fn::Fn(ApplicationHandle: AppHandle, Environment:
//!   Arc<MountainEnvironment>) -> Result<(), Error_Common::Enum>`: resolves the
//!   binary, sweeps stale Grove processes against the resolved binary through
//!   `Hosted::Platform::Process::Sweep::Sweep_Listener::Fn`, spawns the sidecar
//!   through the shared `Hosted::Platform::Process::Supervisor` with a
//!   declarative `ChildSpecification` named `"grove"` (owned lease, shutdown
//!   order 20, `Immediate` readiness, bounded exponential restart policy 1 s ->
//!   16 s with `MaxRestartAttempts` and `RestartWindowSeconds`, correlated
//!   event/log sink), resets the health monitor, installs the respawn closure
//!   through `With_Respawn` and starts the shared health tick.
//! - `MUST` install the shared exit hook before spawning so a later panic or
//!   exit releases every owned lease, and the supervisor `MUST` attach the
//!   lease immediately after spawn (in its spawn observer, before any IO
//!   forwarding or await) so descendants created by the sidecar stay inside the
//!   Windows job object; a failed attachment is logged through the
//!   `Lease_Failed` event and the hard-kill tree fallback still applies.
//! - `MUST` clear the extension file-system provider registry
//!   (`Environment::FileSystemProvider::Registry::Lookup::Clear::Fn`) and the
//!   reserved subscription registry
//!   (`Environment::MountainEnvironment::SubscriptionProvider::ClearAll::Fn`)
//!   before spawning so a restarted or reloaded extension host starts with no
//!   stale scheme entries or listener handles.
//! - `MUST` also clear the shared extension-storage watch registry
//!   (`Environment::Transport::StorageProvider::WatchExtensionStorage::Clear`)
//!   and the extension sync-key registry
//!   (`Environment::Transport::StorageProvider::Sync::ClearSyncKeys::Fn`)
//!   before spawning so the fresh host starts with no watched extension ids or
//!   sync keys recorded by the previous host.
//! - `MUST` also clear the ext-host terminal ownership map
//!   (`Environment::Runtime::TerminalProvider::Extensions::ClearExtHostTerminals::Fn`),
//!   every registered language provider
//!   (`ApplicationState::State::ExtensionState::ProviderRegistration::Clear`)
//!   and reset the provider-handle counter
//!   (`ApplicationState::State::ExtensionState::ExtensionRegistry::ResetProviderHandle`)
//!   before spawning, so the fresh host owns no terminal mapping, provider
//!   registration or handle left by the previous host.
//! - The correlated sink preserves the historical process log and health lines:
//!   `Spawned` logs the spawn/lease lines, `Exited` clears the extension-storage
//!   watch, sync-key and terminal ownership registries, logs the crash line,
//!   adds the `ProcessCrashed` health issue and logs the health score,
//!   `Restart_Scheduled` logs the scheduling line, `Restart_Refused` logs
//!   suppression/exhaustion, and `Respawn_Started`/`Respawn_Settled`/
//!   `Respawn_Skipped` map to the historical `[GroveManagement]` restart lines.
//! - Spawns a detached task that calls the Grove gRPC client connection,
//!   letting the client own the retry/backoff loop until Grove binds; a failure
//!   is logged as degraded via `dev_log`. Once connected, the task pushes the
//!   real language registry through
//!   `LanguageFeatureProvider::NotifyLanguageIDs` (`$acceptLanguageIds`) so the
//!   ext host's `vscode.languages.getLanguages()` is not empty; because the
//!   gRPC listener accepts before the vanilla ext host handshake installs the
//!   reverse bridge, the idempotent push is repeated across a short handshake
//!   window.
//! - Refuses a missing binary with `FileSystemNotFound` and spawn failures with
//!   `IPCError` naming the resolved binary path and source (mechanism:
//!   `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not await the Grove gRPC connection or send the legacy init
//!   handshake; the sidecar self-handshakes over its protocol.
//! - Does not gate the connect on the route record; the caller
//!   (`InitializeGrove` / the `ExtensionHostGrove` feature) owns whether Grove
//!   runs.
//! - Does not await the health monitor task or guarantee restarts on failure;
//!   the supervisor's restart policy and the respawn worker installed by
//!   `With_Respawn` own respawn. A respawn rebuilds the full specification
//!   through this function so the environment, init data file and stale sweep
//!   are refreshed every attempt.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Launches the Grove sidecar, forwards its IO and starts health monitoring
/// and restart wiring.
pub mod Fn;
