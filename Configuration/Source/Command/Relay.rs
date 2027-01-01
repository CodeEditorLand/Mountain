//! # LibraryMountain::Command::Relay: the UI-side command bridge capability
//!
//! ## Contract
//!
//! - `CommandRelay::RelayCommandRelay` declares `Execute(&self, ID, Args) ->
//!   Result<(), String>` (fire-and-forget) and `ExecuteAwait(&self, ID, Args)
//!   -> Result<Value, String>` (request/reply): both hand a command id and JSON
//!   arguments to whichever surface owns it; implementors own the transport and
//!   callers own the id.
//! - `SkyCommandRelay::RelaySkyCommandRelay::New(ApplicationHandle) ->
//!   SkyCommandRelay::RelaySkyCommandRelay`: builds the relay over the
//!   composition's application handle.
//! - `SkyCommandRelay::RelaySkyCommandRelay` implements
//!   `CommandRelay::RelayCommandRelay`: resolves the `main` webview window per
//!   call and emits `sky://command/execute` with `{ args, id }` for `Execute`,
//!   or `{ RequestIdentifier, Payload: { args, id } }` for `ExecuteAwait`
//!   through `UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn`,
//!   which awaits the matching `ResolveUIRequest` reply (300 s timeout).
//! - `MUST NOT` report success when no relay is composed: `Bootstrap` omits
//!   relay-dependent routes when `Relay` is `None`, so absence stays absence.
//! - Refuses a missing `main` webview and an emit failure (mechanism: `Result`
//!   from `ok_or_else` and `Emitter::emit`); `ExecuteAwait` also refuses an
//!   unavailable application state, a closed response channel and a timeout.
//!
//! ## Limits
//!
//! - Does not hold or cache the main window: it is resolved from the handle on
//!   each call.
//! - Does not guarantee the renderer has installed the `sky://command/execute`
//!   listener; an awaited call that never receives a reply times out after 300
//!   s and removes its pending entry.
//! - Does not implement any command itself; it only emits to Sky.
//! - Composition is outside this module: `Binary::Main::AppLifecycle` passes
//!   `Some(SkyCommandRelay)` under `Capability/CommandRelay`, and a composition
//!   without a workbench passes `None`.
//!
//! Cohesive mechanism: `CommandRelay` and its `SkyCommandRelay` implementation
//! are one capability and transport pair.
//!
//! Because: the main webview is created after command registration, so a
//! relay built during setup has no window to capture yet.

/// The UI-side command bridge contract.
pub mod CommandRelay;

/// Relay implementation for a composition that carries a Sky workbench.
pub mod SkyCommandRelay;
