//! # Mountain::IPC::DevLog: tag-filtered dev logging
//!
//! ## Contract
//!
//! - Declares the helper modules `AliasPath`, `AppDataPrefix`, `DebugOnce`,
//!   `DedupState`, `EmitOTLPSpan`, `FlushDedup`, `InitEager`, `IsBenignEnoent`,
//!   `IsEnabled`, `IsShort`, `NowNano`, `SessionTimestamp` and `WriteToFile`.
//! - `dev_log!(Tag, Format, Args...)`: prints `[DEV:<TAG>] <message>` to stderr
//!   and mirrors it to the session file sink when `cfg!(debug_assertions)` and
//!   `IsEnabled::Fn(Tag)` hold.
//! - `MUST` under `Trace=short` alias the app-data prefix and suppress
//!   consecutive duplicate keys with a `(xN)` tail emitted on key change or
//!   `FlushDedup::Fn`.
//! - `otel_span!(Name, Start, Attrs...)`: forwards start/end nanoseconds and
//!   attributes to `EmitOTLPSpan::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each helper owns its own
//!   behaviour.
//! - In release builds the macro body is still compiled but gated on
//!   `cfg!(debug_assertions)`; it performs no formatting or I/O at runtime.
//! Schema index: this file declares its children and owns only the exported
//! `dev_log!` and `otel_span!` macros.

pub mod AliasPath;

pub mod AppDataPrefix;

pub mod DebugOnce;

pub mod DedupState;

pub mod EmitOTLPSpan;

pub mod FlushDedup;

pub mod InitEager;

pub mod IsBenignEnoent;

pub mod IsEnabled;

pub mod IsShort;

pub mod NowNano;

pub mod SessionTimestamp;

pub mod WriteToFile;

/// Tag-gated dev log; the body is gated on `cfg!(debug_assertions)` so release
/// builds do no runtime work (LLVM dead-codes the format, `IsEnabled` and
/// file-sink path).
///
/// Under `Trace=short` it aliases the long Tauri app-data prefix to `$APP` and
/// collapses consecutive duplicates with a `(xN)` tail.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {

		if cfg!(debug_assertions) && $crate::IPC::DevLog::IsEnabled::Fn($Tag) {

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

/// Convenience macro: emit an OTLP span for an IPC handler.
///
/// The three-argument form passes attributes; the two-argument form passes an
/// empty slice. Usage:
/// `otel_span!("file:readFile", StartNano, &[("path", &Path)]);`
#[macro_export]
macro_rules! otel_span {

	($Name:expr, $Start:expr, $Attrs:expr) => {
		$crate::IPC::DevLog::EmitOTLPSpan::Fn(
			$Name,

			$Start,

			$crate::IPC::DevLog::NowNano::Fn(),

			$Attrs,
		)
	};

	($Name:expr, $Start:expr) => {
		$crate::IPC::DevLog::EmitOTLPSpan::Fn(
			$Name,

			$Start,

			$crate::IPC::DevLog::NowNano::Fn(),

			&[],
		)
	};
}
