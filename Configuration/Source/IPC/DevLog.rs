//! # Mountain::IPC::DevLog: tag-filtered dev logging
//!
//! ## What this is
//!
//! Tag-gated logging used across Mountain (`Trace=vfs,ipc` selective,
//! `Trace=all` everything, `Trace=short` everything-but-firehose with path
//! aliasing + dedupe; mirror to a session log when `Record=1` or `Trace` in a
//! debug build): declares the sibling modules (`AliasPath`, `AppDataPrefix`,
//! `DebugOnce`, `DedupState`, `EmitOTLPSpan`, `FlushDedup`, `InitEager`,
//! `IsBenignEnoent`, `IsEnabled`, `IsShort`, `NowNano`, `SessionTimestamp`,
//! `WriteToFile`) and exports the `dev_log!` (compiled out in release) and
//! `otel_span!` macros.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   helper.
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

/// Tag-gated dev log. Compiled out in release builds.
///
/// Under `Trace=short` aliases the long Tauri app-data prefix
/// to `$APP` and collapses consecutive duplicates with a
/// `(xN)` tail. The body is fully gated on
/// `cfg!(debug_assertions)` so release builds get zero runtime
/// cost (LLVM dead-codes the format / IsEnabled / file-sink
/// path).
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
/// Usage: `otel_span!("file:readFile", StartNano, &[("path", &Path)]);`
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
