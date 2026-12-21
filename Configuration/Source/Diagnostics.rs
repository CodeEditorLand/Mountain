//! # Mountain::Diagnostics: standardized cfg-gated instrumentation
//!
//! ## Contract
//!
//! - `debug_log!(Tag, Format, Args...)`: expands to a `dev_log!`-formatted line
//!   (`[DEV:<TAG>] ...` plus the session file sink) only when the `Debug` Cargo
//!   feature is compiled in and `DebugEnabled(Tag)` holds; otherwise the call
//!   site compiles out to `()`.
//! - `ResearchPreview!(Tag, Format, Args...)`: expands to a `[PREVIEW:<TAG>]
//!   ...` line plus the session file sink only when the `ResearchPreview` Cargo
//!   feature is compiled in and `ResearchPreviewEnabled()` holds; otherwise it
//!   compiles out to `()`.
//! - `otel_span!(Name, StartNano[, Attributes])`: emits one completed span
//!   through the host-neutral `Console::Telemetry::Span_Gated` pipe (tier
//!   `mountain`) only when the `Telemetry` Cargo feature is compiled in,
//!   `TelemetryEnabled(Name)` holds and the Mountain build constants allow
//!   emission (`Capture`/`OTLP` not `false`/`0`/`off`, debug assertions on);
//!   otherwise the call site compiles out to `()`.
//! - `otel_event!(Name[, Attributes])`: emits a zero-duration span (a point
//!   event) through `Console::Telemetry::Event_Gated`, with the same gates.
//! - `MUST` keep the existing span naming conventions: `lifecycle:*`,
//!   `extensions:*`, dotted IPC names (`webview.postMessage`), and the
//!   standardized `mountain:<subsystem>:<verb>` names for parity probes.
//! - `MUST NOT` own the observation pipe: emission goes through
//!   `Substrate/Console`'s neutral `Telemetry` API, so a probe harness or a
//!   generated stub can emit the same events without importing this module.
//!
//! ## Limits
//!
//! - `DebugEnabled` / `ResearchPreviewEnabled` / `TelemetryEnabled` are runtime
//!   gates on top of the compile-time features; a feature-on build still emits
//!   nothing when the runtime gate is off.
//! - `ResearchPreview` is implied by `DebugREPL` (the in-process debugger
//!   feature); both are off by default.
//! - `Telemetry` spans are refused in release builds by `EmitOTLPSpan::Fn`
//!   regardless of this module's runtime gate.
//! - Event spans have zero duration (`start == end`) because the OTLP emission
//!   path carries only start/end nanoseconds.
//!
//! ## Runtime gates
//!
//! - `Trace`: comma-separated tags, as in `IPC::DevLog::IsEnabled`; `all`
//!   enables everything, `otel` / `telemetry` enable every span, and a tag
//!   matches a span when it equals the span name or its leading segment (`tile`
//!   matches `mountain:tile:dispatch`, `lifecycle` matches
//!   `lifecycle:config:initialize`). For telemetry, an unset/empty `Trace`
//!   means "emit" so feature-on builds keep their existing behaviour.
//! - `RUST_LOG`: parsed as a `log::LevelFilter`; `debug`/`trace` enable
//!   `debug_log!`, an unset `RUST_LOG` allows it in debug builds (matching
//!   `Binary::Initialize::LogLevel::Resolve`), and `info`/`warn`/`error`/`off`
//!   suppress it.
//! - `DebugLog`: truthy (`1`/`on`/`true`/`yes`) forces `debug_log!` on.
//! - `ResearchPreview` / `DebugREPL`: truthy enables `ResearchPreview!`.
//! - `Trace=research` or `Trace=research-preview` enables `ResearchPreview!`
//!   without the environment flag.
//! - The variable spellings (`Trace`, `RUST_LOG`, `DebugLog`,
//!   `ResearchPreview`) are owned by `Common::Probe::Diagnostics`; these gates
//!   reference its constants rather than re-typing the literals.

#[cfg(feature = "Telemetry")]
use crate::Binary::Build::Telemetry::Constants;
#[cfg(any(feature = "Debug", feature = "ResearchPreview"))]
use crate::IPC::DevLog::{IsEnabled, WriteToFile};
#[cfg(feature = "Telemetry")]
use crate::IPC::DevLog::NowNano as DevLogNowNano;

/// Nanosecond timestamp for a span start; compiled only with the `Telemetry`
/// feature so untracked builds pay no clock read.
#[cfg(feature = "Telemetry")]
pub fn NowNano() -> u64 { DevLogNowNano::Fn() }

/// Whether an environment variable holds a truthy value
/// (`1`/`on`/`true`/`yes`).
#[cfg(any(feature = "Debug", feature = "ResearchPreview"))]
pub fn EnvTruthy(Name:&str) -> bool {
	matches!(
		std::env::var(Name).ok().as_deref().map(str::trim),
		Some("1") | Some("on") | Some("true") | Some("yes")
	)
}

/// Whether a `Trace` tag selects `Tag`.
///
/// `DefaultWhenUnset` is returned when `Trace` is unset or empty.
#[cfg(any(
	feature = "Debug",
	feature = "ResearchPreview",
	feature = "Telemetry"
))]
pub fn TraceAllows(Tag:&str, DefaultWhenUnset:bool) -> bool {
	match std::env::var(Common::Probe::Diagnostics::Variable_Trace) {
		Err(_) => DefaultWhenUnset,

		Ok(Value) => {
			let Trimmed = Value.trim();

			if Trimmed.is_empty() {
				return DefaultWhenUnset;
			}

			let Lower = Tag.to_lowercase();

			Trimmed.split(',').map(|Each| Each.trim().to_lowercase()).any(
				|Entry| {
					Entry == "all"
						|| Entry == "otel"
						|| Entry == "telemetry"
						|| Entry == Lower
						|| Lower.starts_with(&format!("{}:", Entry))
						|| Lower.starts_with(&format!("{}.", Entry))
				},
			)
		},
	}
}

/// Whether `Tag` is selected by the existing `dev_log!` `Trace` rules.
#[cfg(any(feature = "Debug", feature = "ResearchPreview"))]
pub fn TraceTagEnabled(Tag:&str) -> bool {
	IsEnabled::Fn(Tag) || TraceAllows(Tag, false)
}

/// Leading tag of a span name: `mountain:tile:dispatch` -> `tile`,
/// `lifecycle:config:initialize` -> `lifecycle`.
#[cfg(feature = "Telemetry")]
fn SpanTag(Name:&str) -> &str {
	let Rest = Name.strip_prefix("mountain:").unwrap_or(Name);

	Rest.split([':', '.']).next().unwrap_or(Rest)
}

/// Runtime gate for `debug_log!`.
///
/// Requires the `Debug` feature and debug assertions, then accepts
/// `DebugLog=1`, a matching `Trace` tag, `RUST_LOG=debug|trace`, or an
/// unset `RUST_LOG` in a debug build.
#[cfg(feature = "Debug")]
pub fn DebugEnabled(Tag:&str) -> bool {
	if !cfg!(feature = "Debug") || !cfg!(debug_assertions) {
		return false;
	}

	if EnvTruthy(Common::Probe::Diagnostics::Variable_DebugLog)
		|| TraceTagEnabled(Tag)
	{
		return true;
	}

	match std::env::var(Common::Probe::Diagnostics::Variable_RUST_LOG)
		.ok()
		.and_then(|Value| Value.parse::<log::LevelFilter>().ok())
	{
		Some(Level) => {
			matches!(Level, log::LevelFilter::Trace | log::LevelFilter::Debug)
		},

		None => true,
	}
}

/// Runtime gate for `ResearchPreview!`.
///
/// Requires the `ResearchPreview` feature (implied by `DebugREPL`) and one
/// of `ResearchPreview=1`, `DebugREPL=1`, or a `research`/`research-preview`
/// `Trace` tag.
#[cfg(feature = "ResearchPreview")]
pub fn ResearchPreviewEnabled() -> bool {
	if !cfg!(feature = "ResearchPreview") {
		return false;
	}

	EnvTruthy(Common::Probe::Diagnostics::Variable_ResearchPreview)
		|| EnvTruthy("DebugREPL")
		|| TraceTagEnabled("research-preview")
		|| TraceTagEnabled("research")
}

/// Runtime gate for `otel_span!` / `otel_event!`.
///
/// Requires the `Telemetry` feature, debug assertions, and a `Trace` value
/// that selects the span's tag (or `all`/`otel`/`telemetry`); an unset
/// `Trace` allows emission.
#[cfg(feature = "Telemetry")]
pub fn TelemetryEnabled(Name:&str) -> bool {
	if !cfg!(feature = "Telemetry") || !cfg!(debug_assertions) {
		return false;
	}

	let Tag = SpanTag(Name);

	TraceAllows(Tag, true) || TraceAllows(Name, false)
}

/// Write one `debug_log!` line in the `dev_log!` format to stderr and the
/// session file sink.
#[cfg(feature = "Debug")]
pub fn DebugWrite(Tag:&str, Message:&str) {
	let Formatted = format!("[DEV:{}] {}", Tag.to_uppercase(), Message);

	eprintln!("{}", Formatted);

	WriteToFile::Fn(&Formatted);
}

/// Write one `ResearchPreview!` line to stderr and the session file sink.
#[cfg(feature = "ResearchPreview")]
pub fn ResearchPreviewWrite(Tag:&str, Message:&str) {
	let Formatted = format!("[PREVIEW:{}] {}", Tag.to_uppercase(), Message);

	eprintln!("{}", Formatted);

	WriteToFile::Fn(&Formatted);
}

/// Whether Mountain's build-time telemetry constants allow OTLP emission
/// (the same `Capture`/`OTLP` constants and debug-assertions rule
/// `IPC::DevLog::EmitOTLPSpan` applies; the pipe itself is neutral).
#[cfg(feature = "Telemetry")]
fn EmissionAllowed() -> bool {
	if !cfg!(debug_assertions) {
		return false;
	}

	if matches!(Constants::Capture::Const, "false" | "0" | "off") {
		return false;
	}

	if matches!(Constants::OTLP::Const, "false" | "0" | "off") {
		return false;
	}

	true
}

/// Emit one completed OTLP span through the host-neutral Console pipe.
#[cfg(feature = "Telemetry")]
pub fn EmitSpan(Name:&str, StartNano:u64, Attributes:&[(&str, &str)]) {
	if !TelemetryEnabled(Name) || !EmissionAllowed() {
		return;
	}

	Console::Telemetry::Span_Gated(
		Name,
		"mountain",
		StartNano,
		DevLogNowNano::Fn(),
		Attributes,
		None,
		true,
	);
}

/// Emit one point-in-time event as a zero-duration OTLP span through the
/// host-neutral Console pipe.
#[cfg(feature = "Telemetry")]
pub fn EmitEvent(Name:&str, Attributes:&[(&str, &str)]) {
	if !TelemetryEnabled(Name) || !EmissionAllowed() {
		return;
	}

	Console::Telemetry::Event_Gated(Name, "mountain", Attributes, true);
}

/// `debug_log!`-style statement: compiled out unless `feature = "Debug"`.
#[macro_export]
macro_rules! debug_log {

	($Tag:expr, $($Argument:tt)*) => {{
		#[cfg(feature = "Debug")]
		{
			if $crate::Diagnostics::DebugEnabled($Tag) {
				$crate::Diagnostics::DebugWrite(
					$Tag,

					&format!($($Argument)*),
				);
			}
		}
	}};
}

/// Research-preview statement: compiled out unless
/// `feature = "ResearchPreview"` (implied by `DebugREPL`).
#[macro_export]
macro_rules! ResearchPreview {

	($Tag:expr, $($Argument:tt)*) => {{
		#[cfg(feature = "ResearchPreview")]
		{
			if $crate::Diagnostics::ResearchPreviewEnabled() {
				$crate::Diagnostics::ResearchPreviewWrite(
					$Tag,

					&format!($($Argument)*),
				);
			}
		}
	}};
}

/// Emit an OTLP span for a completed operation; compiled out unless
/// `feature = "Telemetry"`.
///
/// The three-argument form passes attributes; the two-argument form passes an
/// empty slice. Usage:
/// `otel_span!("mountain:tile:dispatch", Start, &[("tile.surface", Surface)]);`
#[macro_export]
macro_rules! otel_span {
	($Name:expr, $Start:expr, $Attrs:expr) => {{
		#[cfg(feature = "Telemetry")]
		{
			$crate::Diagnostics::EmitSpan($Name, $Start, $Attrs);
		}
	}};

	($Name:expr, $Start:expr) => {{
		#[cfg(feature = "Telemetry")]
		{
			$crate::Diagnostics::EmitSpan($Name, $Start, &[]);
		}
	}};
}

/// Emit a point-in-time OTLP event (zero-duration span); compiled out unless
/// `feature = "Telemetry"`.
#[macro_export]
macro_rules! otel_event {
	($Name:expr, $Attrs:expr) => {{
		#[cfg(feature = "Telemetry")]
		{
			$crate::Diagnostics::EmitEvent($Name, $Attrs);
		}
	}};

	($Name:expr) => {{
		#[cfg(feature = "Telemetry")]
		{
			$crate::Diagnostics::EmitEvent($Name, &[]);
		}
	}};
}
