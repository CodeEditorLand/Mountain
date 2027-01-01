//! # LibraryMountain::IPC::WindServiceHandlers::LocalTranscription::Backend: the on-device speech engine contract
//!
//! ## Contract
//!
//! - `Target_Supported() -> bool`: whether this platform/architecture is one of
//!   the targets for which the upstream Foundry Local native runtime is
//!   published (`darwin-arm64`, `linux-x64`, `linux-arm64`, `win32-x64`,
//!   `win32-arm64`), matching the stock renderer's `SUPPORTED_TARGETS` probe.
//! - `Engine_Present() -> bool`: whether an on-device speech engine runtime is
//!   installed on this host. Land ships no Foundry Local native runtime and no
//!   model engine, so it answers `false`; this function is the one seam a
//!   future engine fills.
//! - `Supported() -> bool`: `Engine_Present() && Target_Supported()`; whether
//!   on-device transcription can run in this environment.
//! - `Probe() -> ProbeRow`: the host capability probe row: the platform target
//!   answer, the engine answer and the resulting `Supported` state.
//! - `Status() -> Value`: the model status the stock renderer expects: `{
//!   state: 'error', error: 'unsupported' }` when the platform target is
//!   unsupported (matching the upstream web/no-engine implementation), or a
//!   typed `error` status naming the missing engine when the target is
//!   supported but no engine is present.
//! - `Refuse() -> Result<Value, String>`: the typed refusal for `importModel`
//!   and `start`, carrying the upstream `On-device transcription is not
//!   supported in this environment.` message when the target is unsupported and
//!   the missing-engine message otherwise.
//! - `MUST` report the unavailable state rather than a fake ready model or a
//!   silent success (mechanism: `Result::Err` for start/import and the error
//!   status for `getModelStatus`).
//!
//! ## Limits
//!
//! - Does not download or load a model, spawn a worker, or implement the
//!   Foundry Local streaming ASR engine, the model import pack format or the
//!   `dictationRuntime` download.
//! - Does not emit `onDidChangeModelStatus` or `onDidTranscribe` events:
//!   nothing changes while no engine exists.
//! - The stock renderer decides its own `isSupported` from platform and
//!   architecture alone, so on a supported target it still calls this channel
//!   and receives the truthful unavailable status.
//!
//! Because: dictation must be honestly unavailable rather than hanging on a
//! worker that never starts or pretending to transcribe audio.

/// The upstream refusal text for an unavailable on-device transcription
/// backend.
pub const UnsupportedMessage: &str =
	"On-device transcription is not supported in this environment.";

/// The platform/architecture targets for which the Foundry Local native
/// runtime is published (the stock renderer's `SUPPORTED_TARGETS`).
pub const SUPPORTED_TARGETS: &[&str] =
	&["darwin-arm64", "linux-x64", "linux-arm64", "win32-x64", "win32-arm64"];

/// The host capability probe row for on-device transcription.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProbeRow {
	/// Whether the platform/architecture is a published Foundry Local target.
	pub Target_Supported: bool,

	/// Whether an on-device speech engine runtime is present on this host.
	pub Engine_Present: bool,

	/// Whether on-device transcription can run in this environment.
	pub Supported: bool,
}

/// Maps one Node platform name to its target-table spelling.
fn Platform_Name(Value: &str) -> &str {
	match Value {
		"windows" => "win32",

		"macos" => "darwin",

		Other => Other,
	}
}

/// Maps one Node architecture name to its target-table spelling.
fn Arch_Name(Value: &str) -> &str {
	match Value {
		"x86_64" => "x64",

		"aarch64" => "arm64",

		"x86" => "ia32",

		Other => Other,
	}
}

/// Whether one explicit platform and architecture pair is a published target.
pub fn Target_Matches(Platform: &str, Arch: &str) -> bool {
	SUPPORTED_TARGETS.contains(
		&format!("{}-{}", Platform_Name(Platform), Arch_Name(Arch)).as_str(),
	)
}

/// Whether this platform/architecture is a published Foundry Local target.
pub fn Target_Supported() -> bool {
	Target_Matches(std::env::consts::OS, std::env::consts::ARCH)
}

/// Whether an on-device speech engine runtime is present on this host.
pub fn Engine_Present() -> bool { false }

/// Whether on-device transcription can run in this environment.
pub fn Supported() -> bool { Engine_Present() && Target_Supported() }

/// The host capability probe row for on-device transcription.
pub fn Probe() -> ProbeRow {
	let Target_Supported = Target_Supported();

	let Engine_Present = Engine_Present();

	ProbeRow {
		Target_Supported,

		Engine_Present,

		Supported: Engine_Present && Target_Supported,
	}
}

/// The model status the stock renderer expects for the unavailable backend.
pub fn Status() -> Value {
	if !Target_Supported() {
		return json!({ "error": "unsupported", "state": "error" });
	}

	json!({
		"error": "no on-device transcription engine is configured",
		"errorCode": "engine",
		"state": "error",
	})
}

/// Refuses an on-device transcription operation while no engine is available.
pub fn Refuse() -> Result<Value, String> {
	if !Target_Supported() {
		return Err(String::from(UnsupportedMessage));
	}

	Err(String::from(
		"On-device transcription has no engine configured in this build.",
	))
}

#[cfg(test)]
mod Test {
	use super::{Probe, Target_Matches, Target_Supported};

	#[test]
	fn Target_Table_Matches_The_Stock_Renderer() {
		assert!(Target_Matches("windows", "x86_64"));

		assert!(Target_Matches("macos", "aarch64"));

		assert!(Target_Matches("linux", "x86_64"));

		assert!(!Target_Matches("macos", "x86_64"));

		assert!(!Target_Matches("windows", "x86"));
	}

	#[test]
	fn Probe_Reports_The_Engine_Seam() {
		let Row = Probe();

		assert_eq!(Row.Target_Supported, Target_Supported());

		assert!(!Row.Engine_Present);

		assert!(!Row.Supported);
	}
}

use serde_json::{Value, json};
