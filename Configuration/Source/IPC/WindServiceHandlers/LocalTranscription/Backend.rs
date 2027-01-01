//! # LibraryMountain::IPC::WindServiceHandlers::LocalTranscription::Backend: the on-device speech engine contract
//!
//! ## Contract
//!
//! - `Supported() -> bool`: whether an on-device speech engine is available on
//!   this host. Land ships no Foundry Local native runtime and no model engine,
//!   so it answers `false`; this function is the one seam a future engine fills.
//! - `Status() -> Value`: the model status the stock renderer expects:
//!   `{ state: 'error', error: 'unsupported' }` while no engine is available
//!   (matching the upstream web/no-engine implementation), or a typed
//!   `error` status naming the missing engine when a platform claims support.
//! - `Refuse() -> Result<Value, String>`: the typed refusal for
//!   `importModel` and `start`, carrying the upstream
//!   `On-device transcription is not supported in this environment.` message.
//! - `MUST` report the unavailable state rather than a fake ready model or a
//!   silent success (mechanism: `Result::Err` for start/import and the error
//!   status for `getModelStatus`).
//!
//! ## Limits
//!
//! - Does not download or load a model, spawn a worker, or implement the
//!   Foundry Local streaming ASR engine, the model import pack format or the
//!   `dictationRuntime` download.
//! - Does not emit `onDidChangeModelStatus` or `onDidTranscribe` events: nothing
//!   changes while no engine exists.
//!
//! Because: dictation must be honestly unavailable rather than hanging on a
//! worker that never starts or pretending to transcribe audio.

/// The upstream refusal text for an unavailable on-device transcription backend.
pub const UnsupportedMessage:&str =
	"On-device transcription is not supported in this environment.";

/// Whether an on-device speech engine is available on this host.
pub fn Supported() -> bool { false }

/// The model status the stock renderer expects for the unavailable backend.
pub fn Status() -> Value {
	if !Supported() {
		return json!({ "state": "error", "error": "unsupported" });
	}

	json!({
		"state": "error",
		"error": "no on-device transcription engine is configured",
		"errorCode": "engine",
	})
}

/// Refuses an on-device transcription operation while no engine is available.
pub fn Refuse() -> Result<Value, String> {
	if !Supported() {
		return Err(String::from(UnsupportedMessage));
	}

	Err(String::from(
		"On-device transcription has no engine configured in this build.",
	))
}

use serde_json::{Value, json};
