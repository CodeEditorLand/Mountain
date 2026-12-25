//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugServiceReload: `extensionhostdebugservice:reload` handler
//!
//! ## Contract
//!
//! - `Dispatch::Fn::Fn(ApplicationHandle, RunTime, SessionID) -> Result<Value,
//!   String>`: resolves the target sidecar from the debug session registered
//!   under `SessionID` (`DebugSessionEntry.SideCarIdentifier`, default
//!   `cocoon-main`), emits `sky://exthost/debug-reload` with `{ phase:
//!   "Reloading", sessionId, sidecar }`, and notifies that sidecar with
//!   `extensionHost.reload` and payload `{ sessionId }` (omitted when the
//!   session id is empty).
//! - Refuses a missing/not-ready extension host with an explicit error
//!   (`extensionhostdebugservice:reload: extension host not ready: ...`) when
//!   no Cocoon process exists or the resolved sidecar is not connected
//!   (mechanism: `GetCocoonPID` /
//!   `Vine::Client::Connection::IsClientConnected`).
//! - Refuses a failed notification with the underlying Vine error; a
//!   `sky://exthost/debug-reload` event with `phase: "Failed"` is emitted
//!   before the error is returned.
//! - Reload reattaches through the existing health-monitor restart path: the
//!   vanilla ext host terminates (deactivate + storage flush) and exits the
//!   Cocoon process; `MonitorCocoonHealthTask` observes the exit and schedules
//!   `SpawnRestartHandler`'s respawn after its 1 s backoff. The handler calls
//!   `PrepareReloadRestart` before sending so a one-shot `ForceRestart`
//!   bypasses an exhausted crash-loop budget, and polls `PollCocoonExit` +
//!   `GetCocoonPID` for a different PID for up to 15 s (ext-host 5 s budget +
//!   Cocoon flush + 1 s backoff + spawn margin). On success it emits
//!   `sky://exthost/debug-reload` with `{ phase: "Reattached", sessionId,
//!   sidecar, pid }` and answers the discard ack.
//! - On a 15 s timeout, `MUST` call `HardKillCocoon` (hard-kill only on
//!   timeout), queue the respawn through `ScheduleReloadRestart` (the hard kill
//!   takes the child handle before the monitor can observe the exit), and wait
//!   up to 10 s more for the new PID; a still missing new PID emits `phase:
//!   "Failed"` and returns an explicit error.
//!
//! ## Limits
//!
//! - Does not call `InitializeCocoon` itself: that would race the health
//!   monitor's restart thread (a second Cocoon on the same gRPC port). If the
//!   monitor's single restart attempt fails, reload returns an explicit error
//!   and the caller must retry.
//! - The reload's `ForceRestart` grants one fresh restart budget; the normal
//!   crash-loop ceiling still applies to later failures. A failed notification
//!   calls `CancelReloadRestart` so the force flag is not left armed.
//! - Does not verify the reattached host's handshake or extension activation;
//!   it reports only that a new Cocoon PID appeared.
//! - A graceful exit whose health-monitor restart is already pending when the
//!   timeout hard-kill runs can lose its exit event; the recovery wait still
//!   covers a monitor that observes the forced kill.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "DebugServiceReload/Contract.rs"]
pub mod Contract;

#[path = "DebugServiceReload/Lifecycle.rs"]
pub mod Lifecycle;

#[path = "DebugServiceReload/Dispatch.rs"]
pub mod Dispatch;
