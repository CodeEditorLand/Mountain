//! # CreateEffectForRequest::Debug: the debugger methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for `debug.dap-response`, `Debug.Start`,
//!   `Debug.Stop`, `Debug.RegisterConfigurationProvider` and the MainThread
//!   debug-service methods (`startDebugging`, `stopDebugging`,
//!   `customDebugAdapterRequest`, `registerDebugConfigurationProvider`,
//!   `registerDebugAdapterDescriptorFactory`, `getDebugProtocolBreakpoint`,
//!   `registerBreakpoints`, `unregisterBreakpoints`, the `acceptDA*` events and
//!   the debug-visualizer/console registrations).
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - `debug.dap-response` MUST require a non-empty `sessionId` and emit
//!   `sky://debug/dap-message` to the renderer; the emit result is ignored.
//!   When the forwarded message is a DAP `output` event it also emits
//!   `sky://debug/consoleAppend` with `{ sessionId, category, output }`. It
//!   also records the message in `Feature.Debug` (active stack item for
//!   `stopped`/`stackTrace`/`continued`, console lines for `output`) and
//!   forwards non-standard DAP events to Cocoon as
//!   `ExtHostDebugService.$acceptDebugSessionCustomEvent`.
//! - `Debug.Start` MUST treat an empty folder URI as `None` and default the
//!   configuration to `{ "type": "node" }`.
//! - MainThread debug-service methods register through
//!   `Common::Debug::ContractDebug` (`registerDebugConfigurationProvider`,
//!   `registerDebugAdapterDescriptorFactory`), start/stop through
//!   `startDebugging`/`stopDebugging`, forward DAP commands through
//!   `customDebugAdapterRequest`, emit `sky://debug/dap-message` for
//!   `acceptDAMessage` and `sky://debug/consoleAppend` for `appendDebugConsole`
//!   (recording the line in the active session's console buffer in
//!   `Feature.Debug`). `registerBreakpoints` flattens the source/ sourceMulti
//!   DTOs into `Feature.Debug.Breakpoints` and emits
//!   `sky://debug/addBreakpoints` with one record per breakpoint carrying its
//!   `id`, `type`/`kind` (`source`, `function` or `data`), `uri`, 0-based
//!   `line`/`character`, 1-based `lineNumber`/`column` and the `location` range
//!   (function records add `functionName`, data records add `label`/
//!   `dataId`/`canPersist`/`accessType`/`accessTypes`). `unregisterBreakpoints`
//!   removes only the referenced ids and emits `sky://debug/removeBreakpoints`
//!   with the same record shape for every removed source, function or data
//!   breakpoint (source records always carry `uri` + `line`/`column` so Sky can
//!   match URI + line + column, and every record preserves its `id`). The
//!   breakpoint lifecycle is `BreakpointsAdded` (register) ->
//!   `BreakpointsRemoved` (unregister); the invariant is that only the
//!   breakpoints whose ids appear in the unregister call are removed and
//!   emitted, leaving every other breakpoint in the same file untouched.
//!   `getDebugProtocolBreakpoint` reads the stored payload.
//!   `acceptDAError`/`acceptDAExit` write to `sky://debug/consoleAppend`, and
//!   session names/cached markers, debug types, visualizers and visualizer
//!   trees are recorded in `ApplicationState.Feature.MainThread.Services`.
//!   `setDebugSessionName` also forwards the rename to the owning sidecar as
//!   `ExtHostDebugService$acceptDebugSessionNameChanged(sessionDTO, name)` (the
//!   compiled `mainThreadDebugService.js` calls it from
//!   `session.onDidChangeName`), using the session's stored debug type and
//!   sidecar from `Feature.Debug`. An unknown session is refused with an
//!   explicit error and no rename is recorded or forwarded. Provider
//!   unregistration notifications remove the matching handle from `DebugState`
//!   and are acknowledged. `registerDebugConfigurationProvider` also records
//!   the provider's `hasProvide` / `hasResolve` / `hasResolve2` capability
//!   flags in `DebugState` so `StartDebugging` can invoke
//!   `$resolveDebugConfigurationWithSubstitutedVariables` only when the
//!   provider implements it. `acceptDAMessage`, `acceptDAError` and
//!   `acceptDAExit` translate an inline adapter's numeric handle into its
//!   owning session id through `DebugState.GetDebugSessionIDByAdapterHandle`
//!   before emitting (and `acceptDAMessage` also resolves the owning sidecar
//!   from the session entry), falling back to the raw handle text and
//!   `cocoon-main` for unknown adapters. `acceptDAMessage`, `acceptDAError` and
//!   `acceptDAExit` also record the forwarded message/line in `Feature.Debug`
//!   (active stack item and per-session console buffer); `acceptDAMessage` and
//!   `debug.dap-response` fan custom DAP events out to Cocoon.
//! - The URI, handle and clock helpers used by `CreateEffect::Fn` live in
//!   `Utilities`: `URIText::Fn`, `KeyText::Fn`, `AdapterSessionID::Fn` and
//!   `NowMillis::Fn`.
//! - Refuses a method outside the list with `Matches::Fn == false` and
//!   `CreateEffect::Fn == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not spawn or own debug adapter sessions; the debug provider owns
//!   session execution state. It mirrors the active stack item and console
//!   lines that arrive through the inline-adapter/effect channels, and the
//!   spawned/connected adapter readers call the same `ObserveDAPMessage`
//!   observer directly (so both paths share the mirror).
//! - `acceptDAExit` auto-unregisters the inline adapter's session, clears its
//!   adapter handle, emits `sky://debug/sessionEnd` and notifies the owning
//!   sidecar `$acceptDebugSessionTerminated`; spawned/connected adapter readers
//!   do the same through `DebugProvider::Helpers::HandleAdapterExit::Fn`.
//! - Does not report `debug.dap-response` emit failures.
//! - Does not emit active stack-item focus: Sky's `InstallDebug` subscribes to
//!   the workbench debug view model and sends `debug.focusStackFrame` through
//!   Cocoon's reverse bridge to `ExtHostDebugService.$acceptStackFrameFocus`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Debugger method predicate.
#[path = "Debug/Matches.rs"]
pub mod Matches;

/// Debugger effect constructor.
#[path = "Debug/CreateEffect.rs"]
pub mod CreateEffect;

/// Shared URI, handle and clock helpers.
#[path = "Debug/Utilities.rs"]
pub mod Utilities;
