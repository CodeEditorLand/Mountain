//! # LibraryMountain::IPC::DevLog: tag-filtered dev logging
//!
//! ## Contract
//!
//! - Declares the helper modules `AliasPath`, `AppDataPrefix`, `DebugOnce`,
//!   `DedupState`, `EmitOTLPSpan`, `FlushDedup`, `InitEager`, `IsBenignEnoent`,
//!   `IsEnabled`, `IsShort`, `NowNano`, `SessionTimestamp` and `WriteToFile`.
//! - `dev_log!(Tag, Format, Args...)`: prints `[DEV:<TAG>] <message>` to stderr
//!   and mirrors it to the session file sink only when the `DevLog` Cargo
//!   feature is on (the build script emits it for the `debug` profile) and
//!   `IsEnabled::Fn(Tag)` holds; without the feature the macro expands to
//!   nothing, so a product build carries no dev logging at all.
//! - `MUST` under `Trace=short` alias the app-data prefix and suppress
//!   consecutive duplicate keys with a `(xN)` tail emitted on key change or
//!   `FlushDedup::Fn`.
//! - `otel_span!` lives in `Diagnostics` (the standardized cfg-gated layer);
//!   `EmitOTLPSpan::Fn` remains the OTLP emission path it calls.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each helper owns its own
//!   behaviour.
//! - Without the `DevLog` feature the macro body is absent (empty expansion);
//!   `SessionTimestamp`, `IsEnabled`, `IsShort`, `AliasPath`, `AppDataPrefix`,
//!   `DebugOnce`, `IsBenignEnoent` and `NowNano` stay declared for path
//!   derivation and diagnostics. The sink/eager/dedup/OTLP helpers
//!   (`DedupState`, `EmitOTLPSpan`, `FlushDedup`, `InitEager`) are gated on
//!   `any(feature = "DevLog", feature = "Telemetry")` so a product build
//!   carries no dev-log sink code at all.
//! Schema index: this file declares its children and owns only the exported
//! `dev_log!` macro.

pub mod AliasPath;

pub mod AppDataPrefix;

pub mod DebugOnce;

#[cfg(any(feature = "DevLog", feature = "Telemetry"))]
pub mod DedupState;

#[cfg(any(feature = "DevLog", feature = "Telemetry"))]
pub mod EmitOTLPSpan;

#[cfg(any(feature = "DevLog", feature = "Telemetry"))]
pub mod FlushDedup;

#[cfg(any(feature = "DevLog", feature = "Telemetry"))]
pub mod InitEager;

pub mod IsBenignEnoent;

pub mod IsEnabled;

pub mod IsShort;

pub mod NowNano;

pub mod SessionTimestamp;

#[cfg(feature = "DevLog")]
#[path = "DevLog/WriteToFile.rs"]
pub mod WriteToFile;

#[cfg(not(feature = "DevLog"))]
#[path = "DevLog/WriteToFileStub.rs"]
pub mod WriteToFile;

/// Tag-gated dev log; the body is gated on the `DevLog` Cargo feature so a
/// product/release build has no dev logging compiled in at all (the build
/// script emits `DevLog` only when the Cargo profile is `debug`).
///
/// Under `Trace=short` it aliases the long Tauri app-data prefix to `$APP` and
/// collapses consecutive duplicates with a `(xN)` tail.
#[cfg(feature = "DevLog")]
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {

		if $crate::IPC::DevLog::IsEnabled::Fn($Tag) {

			let RawMessage = format!("{}", format_args!($($Argument)*));

			let TagUpper = $Tag.to_uppercase();

			if $crate::IPC::DevLog::IsShort::Fn() {

				let Aliased = $crate::IPC::DevLog::AliasPath::Fn(&RawMessage);

				let Key = format!("{}:{}", TagUpper, Aliased);

				let ShouldPrint = {

					match $crate::IPC::DevLog::DedupState::Const.lock() {
	Ok(mut State) => {

							if State.LastKey == Key {

								State.Count += 1;

								false
							} else {

								let PrevCount = State.Count;

								let HadPrev = !State.LastKey.is_empty();

								State.LastKey = Key;

								State.Count = 1;

								if HadPrev && PrevCount > 1 {

									let Tail = format!("  (x{})", PrevCount);

									eprintln!("{}", Tail);

									$crate::IPC::DevLog::WriteToFile::Fn(&Tail);
								}

								true
							}

	},

	Err(_) => {

							true

	}}
				};

				if ShouldPrint {

					let Formatted = format!("[DEV:{}] {}", TagUpper, Aliased);

					eprintln!("{}", Formatted);

					$crate::IPC::DevLog::WriteToFile::Fn(&Formatted);
				}
			} else {

				let Formatted = format!("[DEV:{}] {}", TagUpper, RawMessage);

				eprintln!("{}", Formatted);

				$crate::IPC::DevLog::WriteToFile::Fn(&Formatted);
			}
		}
	};
}

/// Product/release build: no dev logging exists at all - the macro expands to
/// `()`, so no format string, argument evaluation, stderr write or file sink
/// survives compilation while expression-position call sites stay valid.
#[cfg(not(feature = "DevLog"))]
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {
		()
	};
}

// `otel_span!` is defined in `crate::Diagnostics` (macro-exported at the crate
// root) and emits through `EmitOTLPSpan::Fn` when the `Telemetry` feature and
// runtime `Trace` gate allow it.
