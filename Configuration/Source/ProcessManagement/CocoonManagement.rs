//! # LibraryMountain::ProcessManagement::CocoonManagement: Cocoon sidecar lifecycle
//!
//! ## Contract
//!
//! - Declares the category routers for build environment, state, activation
//!   events, hard kill, launch, health monitoring, bootstrap resolution, panel
//!   restore, seeding, restart handler, stale sweep, log classification and
//!   pattern matching: `Contract`, `State`, `WebSocket`, `Lifecycle`, `Health`,
//!   `Launch` and `Workspace`.
//! - `Contract` owns the port constants (`CocoongRPCPort` default 50052,
//!   `MountaingRPCPort` default 50051), the WebSocket port/secret cells,
//!   backoff parameters (200 ms initial, 2 s ceiling, 30 s budget), handshake
//!   and health constants, and the bundle probe; `State` owns the global
//!   `CocoonHealth`/`CocoonPID` cells and the mirrored PID/exit accessors,
//!   while the child lifecycle, restart budget and correlated log/exit state
//!   live in `Hosted::Platform::Process::Supervisor` under `"cocoon"`;
//!   `WebSocket` owns the one-time WebSocket port and secret.
//! - `Lifecycle::InitializeCocoon::Fn(<ApplicationHandle>, <Environment>) ->
//!   Result<(), Error_Common::Enum>`: skips spawning on `Spawn=0|false` or a
//!   gated-off build, otherwise launches the sidecar.
//! - `Lifecycle::HardKillCocoon::Fn()`: force-terminates the supervised child
//!   after shutdown through the ordered `StopProcessSupervisor` then
//!   `ReleaseSessionScope` phase actions, clearing the file-system provider
//!   registry, reserved subscriptions, shared-storage watches, sync keys and
//!   ext-host terminal ownership (the killed extension host owned every entry).
//! - `State::GetCocoonPID::Fn() -> Option<u32>`,
//!   `State::Record_Exit::Fn(<Code>, <Signal>)` and `State::Last_Exit::Fn() ->
//!   Option<(Option<i32>, Option<String>)>`: read the mirrored PID and record
//!   or read the last child exit.
//! - `Lifecycle::SuppressRestart::Fn()` marks a deliberate shutdown/close so
//!   the supervisor actor records the exit without scheduling a respawn;
//!   `Lifecycle::PrepareReloadRestart::Fn()` clears that suppression and
//!   requests one budget-bypassing restart;
//!   `Lifecycle::CancelReloadRestart::Fn()` drops a failed reload request;
//!   `Lifecycle::AllowRestart::Fn()` rolls a failed close back to normal
//!   restart behaviour; `Lifecycle::ScheduleReloadRestart::Fn()` queues a
//!   reload respawn after a timeout hard-kill; `Lifecycle::PollCocoonExit::Fn()
//!   -> bool` reads the supervisor's running state so shutdown/close/reload
//!   observe an exit without waiting for the monitor tick.
//! - `WebSocket::WSPort::Fn() -> u16` and `WebSocket::WSSecretHex::Fn() ->
//!   String`: read the one-time WebSocket port and secret, returning `0`/empty
//!   before initialization.
//! - Refuses `Spawn=0|false` or feature-gated builds by logging and returning
//!   `Ok(())` (mechanism: `match`/`cfg`); launch failures propagate as
//!   `FileSystemNotFound` or `IPCError`.
//!
//! ## Limits
//!
//! - Does not guarantee the child is healthy after launch; the supervisor actor
//!   owns exit observation and crash detection through its event sink.
//! - `MaxRestartAttempts` (5) and `RestartWindowSeconds` (300) are installed in
//!   the supervisor's declarative restart policy; a deliberate reload bypasses
//!   an exhausted budget once.
//! - The suppression/force flags live in the supervisor's persistent per-name
//!   state; an explicit launch (`InitializeCocoon` / `PrepareReloadRestart`)
//!   clears them, while an in-flight respawn keeps a shutdown suppression that
//!   was set during the launch.
//! - `GetCocoonPID` does not prove the process is alive; it only reads the last
//!   stored PID.

/// Port constants, handshake/backoff timings and the bundle probe.
pub mod Contract;

/// Cocoon health monitor state and mirrored PID/exit cells.
pub mod State;

/// One-time WebSocket port and shared-secret cells.
pub mod WebSocket;

/// Launch, hard kill, reload/restart suppression and exit polling.
pub mod Lifecycle;

/// Cocoon healthy-tick health monitoring.
pub mod Health;

/// Cocoon process launch, log classification, restart handler and stale sweep.
pub mod Launch;

/// `workspaceContains:` activation events, panel restore and document seeding.
pub mod Workspace;
