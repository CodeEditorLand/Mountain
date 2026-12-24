//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::ExtensionHostRouter: extension-host command router
//!
//! ## Contract
//!
//! - `route(RunTime, ApplicationHandle, command, Arguments) ->
//!   Option<Result<Value, String>>`: dispatches
//!   `extensionHostStarter:{createExtensionHost,start,kill,getExitInfo,
//!   waitForExit}`, `cocoon:extensionHostMessage` and
//!   `extensionhostdebugservice:{reload,close,attachSession,terminateSession}`.
//! - `attachSession` registers or updates a debug session with the given id;
//!   `terminateSession` unregisters it; both ignore empty session ids.
//! - `attachSession` accepts the positional `[sessionId, port, subId]` shape or
//!   an object `{ sessionId|id, port, subId, pid, debugType|type }`; a supplied
//!   `pid` and `debugType` are recorded on the session entry (default debug
//!   type `extensionHost`), and an existing entry's stdin sender is preserved.
//! - `close` emits/notifies through `DebugServiceClose` with the real session
//!   id and then unregisters the named debug session; `reload` emits/notifies
//!   through `DebugServiceReload` with the real session id, waits for the
//!   reattached Cocoon PID, and keeps the session registered. Both handlers
//!   resolve the target sidecar from the debug session entry (default
//!   `cocoon-main`) and refuse a not-ready extension host explicitly.
//! - `MUST` acknowledge the extension-development debug commands (`attach`,
//!   `terminate`, `attachToCurrentWindowRenderer`,
//!   `openExtensionDevelopmentHostWindow`) with `null`.
//! - Refuses any other command with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `attachSession` cannot attach an mpsc stdin sender from JSON, so
//!   `StdinSender` stays `None` (or the existing sender when the session was
//!   already registered); a session without a PID keeps `None`.
//! - Does not validate the port argument.

#[path = "ExtensionHostRouter/Attach_Arguments.rs"]
pub mod Attach_Arguments;

#[path = "ExtensionHostRouter/Session_Argument.rs"]
pub mod Session_Argument;

#[path = "ExtensionHostRouter/route.rs"]
pub mod route;
