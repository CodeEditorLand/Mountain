//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Span::IPCSpanName: IPC span naming
//!
//! ## Contract
//!
//! - `Fn(command, OutcomeOk) -> String`: the shared
//!   `land:mountain:ipc:{command}` convention with an `:error` suffix on
//!   failure; only the wire method name enters the name, never arguments or
//!   error text.
//!
//! ## Limits
//!
//! - Wrapper over `Common::Generated::TelemetrySchema::IPCSpanName`; compiled
//!   only under `Telemetry` or `test`.

/// OTLP span name for one IPC invocation outcome: the shared
/// `land:mountain:ipc:{command}` convention with an `:error` suffix on failure.
///
/// Used by the early-return Reactor fast paths, which never reach the tail
/// emission of `Fn`; the tail builds the same name. Only the wire method name
/// enters the name - arguments and error text never do.
#[cfg(any(feature = "Telemetry", test))]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) fn Fn(
	command: &str,
	OutcomeOk: bool,
) -> String {
	Common::Generated::TelemetrySchema::IPCSpanName(command, !OutcomeOk)
}
