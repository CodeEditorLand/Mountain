//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::ForwardCocoonLogs: Cocoon log classification
//!
//! ## Contract
//!
//! - `Struct::New()`: a fresh per-launch classifier with no suppressed stderr
//!   stack.
//! - `Struct::Fn(&mut self, Record: &Log_Record)`: forwards one correlated
//!   supervisor log record to `dev_log!` with the historical Cocoon
//!   classification:
//!   - stdout tagged lines use their tag (`bootstrap-stage`, `ext-activate`,
//!     `config-prime`, `breaker`), other stdout lines use `cocoon`;
//!   - benign stderr lines and stack frames of a benign head use
//!     `cocoon-stderr-verbose`, other stderr lines log a warning on `cocoon`.
//! - `MUST` keep the stderr stack suppression state in the
//!   `LaunchForwardCocoonLogs` instance owned by the launch event sink, so
//!   every launch starts clean.
//!
//! ## Limits
//!
//! - Does not persist lines or re-emit them elsewhere; the supervisor already
//!   owns line splitting, correlation (`Name`, generation, PID, stream,
//!   sequence) and bounded draining. Pipe EOF/read-error log lines from the old
//!   detached forwarders are not reproduced by the supervisor pump.
//! - Tagging applies to stdout only; stderr classification is substring-based.

/// Per-launch Cocoon log classifier and forwarder.
pub(crate) struct LaunchForwardCocoonLogs {
	/// Whether the previous stderr line opened a suppressed stack trace.
	Suppress_Stack: bool,
}

impl LaunchForwardCocoonLogs {
	/// A fresh classifier with no suppressed stderr stack.
	pub(crate) fn New() -> Self { Self { Suppress_Stack: false } }

	/// Forwards one correlated log record with Cocoon's tag and warning rules.
	pub(crate) fn Fn(&mut self, Record: &Log_Record) {
		use Hosted::Platform::Process::Supervisor::Log_Record::Log_Stream;

		let Line = Record.Line.as_str();

		match Record.Stream {
			Log_Stream::Stdout => {
				match ExtractDevTag(Line) {
					Some(Tag) => {
						match Tag.as_str() {
							"bootstrap-stage" => {
								dev_log!(
									"bootstrap-stage",
									"[Cocoon stdout] {}",
									Line
								)
							},

							"ext-activate" => {
								dev_log!(
									"ext-activate",
									"[Cocoon stdout] {}",
									Line
								)
							},

							"config-prime" => {
								dev_log!(
									"config-prime",
									"[Cocoon stdout] {}",
									Line
								)
							},

							"breaker" => {
								dev_log!("breaker", "[Cocoon stdout] {}", Line)
							},

							_ => {
								dev_log!("cocoon", "[Cocoon stdout] {}", Line)
							},
						}
					},

					None => {
						dev_log!("cocoon", "[Cocoon stdout] {}", Line)
					},
				}
			},

			Log_Stream::Stderr => {
				let Trimmed = Line.trim_start();

				if self.Suppress_Stack
					&& (Trimmed.starts_with("at ")
						|| Trimmed.starts_with("code: '")
						|| Trimmed == "}"
						|| Trimmed.is_empty())
				{
					dev_log!(
						"cocoon-stderr-verbose",
						"[Cocoon stderr] {}",
						Line
					);

					return;
				}

				self.Suppress_Stack = false;

				let Benign = Line.contains(": is already signed")
					|| Line.contains(": replacing existing signature")
					|| Line.contains("DeprecationWarning:")
					|| Line.contains("--trace-deprecation")
					|| Line.contains("--trace-warnings");

				let BenignHead = Line
					.contains("EntryNotFound (FileSystemError):")
					|| Line.contains("FileNotFound (FileSystemError):")
					|| Line.contains("[LandFix:UnhandledRejection]")
					|| Line.starts_with("[Patcher] unhandledRejection:")
					|| Line.starts_with("[Patcher] uncaughtException:");

				if BenignHead {
					self.Suppress_Stack = true;
				}

				if Benign || BenignHead {
					dev_log!(
						"cocoon-stderr-verbose",
						"[Cocoon stderr] {}",
						Line
					);
				} else {
					dev_log!("cocoon", "warn: [Cocoon stderr] {}", Line);
				}
			},
		}
	}
}

use Hosted::Platform::Process::Supervisor::Log_Record::Log_Record;

use crate::{ProcessManagement::ExtractDevTag::Fn as ExtractDevTag, dev_log};
