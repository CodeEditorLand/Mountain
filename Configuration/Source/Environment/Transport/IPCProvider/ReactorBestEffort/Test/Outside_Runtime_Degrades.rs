//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Outside_Runtime_Degrades: submitting without a Tokio runtime degrades predictably
//!
//! ## Contract
//!
//! - `Proactor::submit` called from a thread with no Tokio runtime MUST return
//!   `Outcome::Degraded` with the fallback detail, increment `degraded`, leave
//!   `submitted`/`pending`/`delivered` at zero, and MUST NOT call the transport
//!   or panic.
//!
//! ## Limits
//!
//! - The test is a plain `#[test]` on a libtest thread, which has no Tokio
//!   runtime context.

#[test]
fn Submit_Outside_Tokio_Runtime_Degrades_Without_Panicking() {
	let transport = Arc::new(FakeTransport::new());

	let proactor = proactor(&transport, config(4, 4, 2));

	assert_eq!(
		proactor.submit(job("cocoon", "no-runtime")),
		Outcome::degraded((), "no Tokio runtime; notification not scheduled")
	);

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.degraded.Value(), 1);

	assert_eq!(snapshot.submitted.Value(), 0);

	assert_eq!(snapshot.pending.Value(), 0);

	assert_eq!(snapshot.delivered.Value(), 0);

	assert_eq!(snapshot.failed.Value(), 0);

	assert_eq!(snapshot.dropped.Value(), 0);

	assert_eq!(snapshot.queued_offline.Value(), 0);

	assert!(snapshot.last_gaps.is_empty());

	assert_eq!(transport.delivered_count(), 0);

	assert_eq!(transport.offline_count(), 0);

	assert_eq!(transport.calls(), 0);
}

use std::sync::Arc;

use ::Hosted::Execution::BestEffort::Outcome::Outcome;

use super::Support::{FakeTransport, config, job, proactor};
