//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Global: process-wide proactor
//!
//! ## Contract
//!
//! - `Shared()` MUST lazily initialize one `Proactor<VineTransport>` per
//!   process in a `OnceLock`, configured by `Configuration::from_env()`, and
//!   return the same `Arc` on every call.
//! - Initialization MUST NOT require a Tokio runtime; only the worker spawned
//!   by a submission needs the runtime current at that submission.
//!
//! ## Limits
//!
//! - Single-runtime assumption: the proactor is process-wide and workers are
//!   spawned on the runtime current at submission time. Submitting from
//!   multiple runtimes is not a supported worker-pool design.
//! - The proactor lives for the process lifetime and is never shut down.

/// The process-wide best-effort notification proactor.
pub fn Shared() -> &'static Arc<Proactor<VineTransport>> {
	static SHARED: OnceLock<Arc<Proactor<VineTransport>>> = OnceLock::new();

	SHARED.get_or_init(|| {
		Proactor::new(Arc::new(VineTransport), Configuration::from_env())
	})
}

use std::sync::{Arc, OnceLock};

use super::{Configuration, Proactor, VineTransport};
