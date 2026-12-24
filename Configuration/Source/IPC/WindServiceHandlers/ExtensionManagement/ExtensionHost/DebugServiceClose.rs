//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugServiceClose: `extensionhostdebugservice:close` handler
//!
//! ## Contract
//!
//! - `Dispatch::Fn::Fn(ApplicationHandle, RunTime, SessionID) -> Result<Value,
//!   String>`: resolves the target sidecar from the debug session registered
//!   under `SessionID` (`DebugSessionEntry.SideCarIdentifier`, default
//!   `cocoon-main`), emits `sky://exthost/debug-close` with `{ phase:
//!   "ShutdownRequested", sessionId, sidecar }`, and notifies that sidecar with
//!   `extensionHost.close` and payload `{ sessionId }` (omitted when the
//!   session id is empty).
//! - Refuses a missing/not-ready extension host with an explicit error
//!   (`extensionhostdebugservice:close: extension host not ready: ...`) when no
//!   Cocoon process exists or the resolved sidecar is not connected (mechanism:
//!   `GetCocoonPID` / `Vine::Client::Connection::IsClientConnected`).
//! - Refuses a failed notification with the underlying Vine error; a
//!   `sky://exthost/debug-close` event with `phase: "Failed"` is emitted before
//!   the error is returned.
//! - After a delivered notification, waits up to 8 s for the Cocoon exit to be
//!   observed (`PollCocoonExit` / `GetCocoonPID` changed or a new `Last_Exit`
//!   record) — the ext-host deactivation budget (5 s) and Cocoon's
//!   storage-flush gate (1.5 s). `SuppressRestart` is called before the send so
//!   the health monitor records the exit without respawning Cocoon.
//!   `HardKillCocoon` is called only when the budget expires without an
//!   observed exit; the handler emits `sky://exthost/debug-close` with `phase:
//!   "Exited"` (and `forced: !ExitObserved`) and answers the discard ack
//!   afterwards.
//!
//! ## Limits
//!
//! - Does not await the ext host's exit directly (the child handle is private
//!   to `CocoonManagement`); `PollCocoonExit` checks it on each 100 ms poll, so
//!   detection no longer depends on the health monitor's 5 s tick.
//! - A restart already queued before `SuppressRestart` is dropped by
//!   `SpawnRestartHandler`'s suppression re-check; a launch already in progress
//!   can still complete and respawn Cocoon after a close.
//! - A graceful exit that the health monitor has not observed by the 8 s budget
//!   is reported only as a forced cleanup (the handler cannot tell an
//!   already-exited child from a stuck one without the private handle).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "DebugServiceClose/Contract.rs"]
pub mod Contract;

#[path = "DebugServiceClose/Dispatch.rs"]
pub mod Dispatch;
