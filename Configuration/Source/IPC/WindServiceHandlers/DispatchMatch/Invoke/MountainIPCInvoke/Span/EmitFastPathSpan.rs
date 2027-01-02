//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Span::EmitFastPathSpan: fast-path OTLP span emission
//!
//! ## Contract
//!
//! - `Fn(Command, StartNano, OutcomeOk, IsHighFrequency)`: emits the one OTLP
//!   span for an outcome returned by a Reactor fast path before the tail
//!   emission of `Fn::Fn`; high-frequency commands return before emitting.
//! - Mirrors the tail emission: `land:mountain:ipc:{command}` (`:error` on
//!   failure) with `Record::SpanLabelsForOutcome(command, ok, None)` labels
//!   under `ReactorObservation`, or only the static `ipc.command` label when
//!   observations are off.
//!
//! ## Limits
//!
//! - Never records an observation, consumes a receipt or changes the caller
//!   result; compiled only with `Telemetry` and at least one Reactor fast path.

/// Emit the one OTLP span for an outcome returned by a Reactor fast path
/// before the tail emission of `Fn` is reached.
///
/// Mirrors the tail emission: the span is named `land:mountain:ipc:{command}`
/// (`:error` on failure) and carries the labels of the native observation the
/// entry wrapper's `Record::Invoke` is about to record for this same outcome
/// (`Record::SpanLabelsForOutcome(command, ok, None)` - a fast-path outcome
/// has no coverage receipt or fallback attributes). With `ReactorObservation`
/// off but `Telemetry` on, only the static `ipc.command` label is attached.
///
/// High-frequency commands return before emitting anything: the caller's
/// `OTLPStart` is zero for them and the dispatcher never traces them. This
/// helper never records an observation, consumes a receipt or changes the
/// caller's result; it is compiled only when `Telemetry` is on (the
/// `otel_span!` macro compiles out otherwise) and at least one Reactor fast
/// path is compiled in.
#[cfg(all(
	feature = "Telemetry",
	any(feature = "ReactorCommands", feature = "ReactorDomainCommands")
))]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) fn Fn(
	Command: &str,

	StartNano: u64,

	OutcomeOk: bool,

	IsHighFrequency: bool,
) {
	if IsHighFrequency {
		return;
	}

	let SpanName = super::IPCSpanName::Fn(Command, OutcomeOk);

	#[cfg(feature = "ReactorObservation")]
	otel_span!(
		&SpanName,
		StartNano,
		&crate::IPC::ReactorObservation::Record::SpanLabelsForOutcome(
			Command, OutcomeOk, None,
		)
	);

	#[cfg(not(feature = "ReactorObservation"))]
	otel_span!(
		&SpanName,
		StartNano,
		&[(
			Common::Generated::TelemetrySchema::OTelAttributes::IPCCommand,
			Command
		)]
	);
}
