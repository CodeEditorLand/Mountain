//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::MountainIPCInvoke: Wind IPC dispatcher
//!
//! ## Contract
//!
//! - `Fn::Fn(ApplicationHandle, command, Arguments, CorrelationID) ->
//!   Result<Value, String>`: internal dispatcher for the Wind IPC path used by
//!   the Tauri command `MountainIPCInvoke` and the `mountain_ipc_invoke` /
//!   `mountain_ipc_invoke_correlated` wrappers; the routing-table contract
//!   lives in `DispatchMatch`.
//! - `DispatchRows::HighFrequencyAck::Fn` acknowledges high-frequency no-op
//!   commands before Echo submission; `DispatchRows::Fn` owns the
//!   `Compositional::Trigger!` dispatch rows, including the tier gates and the
//!   Reactor coverage and `TierIPC` deferral fallbacks. Handler pins and target
//!   verification come from `Common::IPC::Descriptor::Table`, and the custom arm
//!   bodies delegate to the typed `Custom::*` exports in `Custom.rs`.
//! - `NotifyCocoon!(Sidecar, Method, Payload)` submits a non-blocking Cocoon
//!   notification through the shared `Shared::Utilities::ReactorNotify::Notify`
//!   owner under `ReactorBestEffort`, else awaits the original
//!   `SendNotification::Fn` call.
//! - `Span::IPCSpanName::Fn` names and `Span::EmitFastPathSpan::Fn` emits the
//!   single OTLP span of a Reactor fast-path outcome; `DomainFastPath`
//!   classifies wires and decides descriptor-backed admission for the opt-in
//!   `ReactorDomainCommands` fast path.
//! - High-frequency commands skip invoke logging and OTLP spans. Refuses a
//!   cancelled request with an error string, an unknown command with `"Unknown
//!   IPC command: ..."`, and a registered channel without a dispatch arm with
//!   `"IPC channel registered but unimplemented: ..."`, unless `TierIPC` defers
//!   to Cocoon.
//! - Test harness: `Test` proves the `Span::IPCSpanName` convention and the
//!   `DomainFastPath` tier/admission rules; the best-effort notification detail
//!   tests live in the shared `Shared::Utilities::ReactorNotify::Test` owner.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[macro_use]
pub mod NotifyCocoon;

pub mod Fn;

pub mod DispatchRows;

pub mod Custom;

pub mod Span;

pub mod DomainFastPath;

#[cfg(test)]
mod Test;
