//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug: debug session, provider and breakpoint state
//!
//! ## Contract
//!
//! - `DebugState`: holds provider and adapter-factory registrations keyed by
//!   debug type, active sessions keyed by session id, breakpoints keyed by
//!   breakpoint id, the focused session/stack-item/console buffers and the
//!   provided/resolved configuration caches.
//! - `RegisterDebugConfigurationProvider` and
//!   `RegisterDebugAdapterDescriptorFactory`: insert a registration and return
//!   `Ok(())`. Configuration providers are kept both as the latest per-type
//!   entry (`DebugConfigurationProviders`) and in the ordered
//!   `DebugConfigurationProviderLists` so a debug type can register several
//!   providers (`GetDebugConfigurationProviders`).
//! - `NextDAPSequence`/`RegisterPendingDAPRequest`/`ResolvePendingDAPRequest`/
//!   `CancelPendingDAPRequest`: correlate awaited DAP responses by request
//!   `seq`; `ResolvePendingDAPRequest` returns whether a waiter existed.
//! - `SetDebugConfigurationProviderCapabilities`: updates the
//!   `HasProvideMethod` / `HasResolveMethod` / `HasResolve2Method` flags on an
//!   existing provider registration so `StartDebugging` can call
//!   `$resolveDebugConfigurationWithSubstitutedVariables` only for providers
//!   that implement it.
//! - `UnregisterDebugConfigurationProviderByHandle` and
//!   `UnregisterDebugAdapterDescriptorFactoryByHandle`: remove the registration
//!   whose numeric handle matches and return it (`None` when no entry matches).
//! - `RegisterDebugSession`: replaces any entry with the same `SessionID`,
//!   focuses the newly registered session and clears the focused stack item.
//! - `UnregisterDebugSession`: removes the entry and, when it was the focused
//!   session, clears or promotes the active pointer and clears a focused stack
//!   item owned by that session.
//! - `RegisterDebugAdapterHandle` / `GetDebugAdapterHandle` /
//!   `UnregisterDebugAdapterHandle`: store, read and remove the numeric
//!   ext-host debug adapter handle allocated for an inline-implementation
//!   session (used by `SendCommand` and `StopDebugging`).
//! - `GetDebugSessionIDByAdapterHandle`: reverse-looks up the session id that
//!   owns an inline adapter handle (used by the `acceptDA*` effects to emit
//!   messages under the workbench session id).
//! - `AddBreakpoints`/`RemoveBreakpoints`/`GetBreakpoints`: insert or replace
//!   entries by id, remove by id, and return stored `raw` payloads.
//! - `SetActiveDebugSession`/`GetActiveDebugSessionID`/
//!   `ClearActiveDebugSession`: maintain the focused session id recorded by
//!   `StartDebugging` and cleared by `StopDebugging` (the pointer may promote
//!   another still-running session after the active one stops).
//! - `SetActiveStackItem`/`GetActiveStackItem`: maintain the focused
//!   `stackFrame`/`thread` DTO derived from DAP `stopped`, `stackTrace`,
//!   `continued` and exit messages.
//! - `AppendDebugConsole`/`GetDebugConsole`/`GetAllDebugConsoles`: maintain a
//!   per-session console buffer (`{ sessionId, lines }`) for
//!   `GetActiveDebugConsole` and diagnostics.
//! - `SetProvidedConfigurations`/`GetProvidedConfigurations` and
//!   `SetResolvedConfiguration`/`GetResolvedConfiguration`: cache the last
//!   configurations a provider supplied/resolved per debug type.
//!
//! ## Limits
//!
//! - The `Result<(), String>` register methods never return `Err`.
//! - A missing debug type, session id or breakpoint id yields `None`; removing
//!   an absent breakpoint is a no-op.
//! - Capability flags default to `false` when the provider was registered
//!   without them; `SetDebugConfigurationProviderCapabilities` returns `Err`
//!   when no provider is registered for the type.
//! - `AddBreakpoints` stores `Entry.raw` as given; it does not populate `raw`
//!   from the other fields.
//! - Active session, stack item, console buffers and configuration caches are
//!   process-local and are not persisted across restarts.
//! - Debug console buffers retain at most
//!   `DebugState::MaxRetainedConsoleLines::Value` (10,000) lines per session;
//!   the oldest lines are evicted after every append and the buffer is dropped
//!   when its session is unregistered.

pub mod DebugConfigurationProviderRegistration;

pub mod DebugAdapterDescriptorFactoryRegistration;

pub mod DebugSessionEntry;

pub mod BreakpointEntry;

pub mod DebugState;

/// Typed debug reactors (only compiled under `ReactorDebug`).
#[cfg(feature = "ReactorDebug")]
pub mod Reactor;

mod DefaultTrue;

#[cfg(test)]
mod Test;

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use crate::dev_log;
