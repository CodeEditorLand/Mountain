//! # LibraryMountain::ProcessManagement::GroveManagement: Grove WASM extension host lifecycle
//! 
//! ## Contract
//! 
//! - Declares the category routers for build environment, state, activation
//!   events, hard kill, launch, health monitoring, bootstrap resolution,
//!   panel restore, seeding, restart handler, stale sweep, log classification
//!   and pattern matching: Contract, State, Lifecycle, Health,
//!   Launch and Workspace.
//! - Contract owns the port constants, handshake/backoff parameters, and
//!   the bundle probe; State owns the global GroveHealth/GrovePID
//!   cells and the mirrored PID/exit accessors, while the child lifecycle,
//!   restart budget and correlated log/exit state live in
//!   Hosted::Platform::Process::Supervisor under "grove";
//!   Lifecycle::InitializeGrove::Fn(<ApplicationHandle>, <Environment>) ->
//!   Result<(), Error_Common::Enum>: skips spawning on Spawn=0|false or a
//!   gated-off build, otherwise launches the sidecar.
//! - Lifecycle::HardKillGrove::Fn(): force-terminates the supervised child
//!   after shutdown through the ordered StopProcessSupervisor then
//!   ReleaseSessionScope phase actions.
//! - State::GetGrovePID::Fn() -> Option<u32>,
//!   State::Record_Exit::Fn(<Code>, <Signal>) and State::Last_Exit::Fn() ->
//!   Option<(Option<i32>, Option<String>)>: read the mirrored PID and record
//!   or read the last child exit.
//! - Refuses Spawn=0|false or feature-gated builds by logging and returning
//!   Ok(()) (mechanism: match/cfg); launch failures propagate as
//!   FileSystemNotFound or IPCError.
//! 
//! ## Limits
//! 
//! - Does not guarantee the child is healthy after launch; the supervisor actor
//!   owns exit observation and crash detection through its event sink.
//! - MaxRestartAttempts (5) and RestartWindowSeconds (300) are installed in
//!   the supervisor's declarative restart policy; a deliberate reload bypasses
//!   an exhausted budget once.
//! - The suppression/force flags live in the supervisor's persistent per-name
//!   state; an explicit launch (InitializeGrove / PrepareReloadRestart)
//!   clears them, while an in-flight respawn keeps a shutdown suppression that
//!   was set during the launch.
//! - GetGrovePID does not prove the process is alive; it only reads the last
//!   stored PID.

/// Port constants, handshake/backoff timings and the bundle probe.
pub mod Contract;

/// Grove health monitor state and mirrored PID/exit cells.
pub mod State;

/// Launch, hard kill, reload/restart suppression and exit polling.
pub mod Lifecycle;

/// Grove healthy-tick health monitoring.
pub mod Health;

/// Grove process launch, log classification, restart handler and stale sweep.
pub mod Launch;

/// workspaceContains: activation events, panel restore and document seeding.
pub mod Workspace;
