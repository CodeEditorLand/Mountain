//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Disconnected_Reuses_Offline_Queue: disconnected jobs go to the offline queue port
//!
//! ## Contract
//!
//! - When `is_connected` is false the worker MUST call `enqueue_offline` with
//!   the job, count `queued_offline`, and MUST NOT call `deliver`.
//! - After the transport reports connected again, the next job MUST be
//!   delivered directly and the offline count MUST stay unchanged.
//!
//! ## Limits
//!
//! - The double records `enqueue_offline`; the real adapter delegates to the
//!   existing `Queue::Operations::Enqueue::Fn`, which is verified by inspection
//!   of `VineTransport`.

use std::sync::Arc;

use super::Support::{FakeTransport, config, job, proactor, wait_until};

#[tokio::test]
async fn Disconnected_Job_Is_Queued_Offline_Not_Delivered() {
	let transport = Arc::new(FakeTransport::new());

	transport.set_connected(false);

	let proactor = proactor(&transport, config(8, 8, 2));

	proactor.submit(job("cocoon", "offline-method"));

	wait_until(|| proactor.metrics().queued_offline.Value() == 1).await;

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.submitted.Value(), 1);

	assert_eq!(snapshot.delivered.Value(), 0);

	assert_eq!(snapshot.failed.Value(), 0);

	assert_eq!(snapshot.retried.Value(), 0);

	assert_eq!(snapshot.pending.Value(), 0);

	assert_eq!(snapshot.queued_offline.Value(), 1);

	assert!(snapshot.last_gaps.is_empty());

	assert_eq!(transport.delivered_count(), 0);

	assert_eq!(transport.offline_methods(), vec!["offline-method"]);

	assert_eq!(transport.calls(), 0);

	assert_eq!(transport.offline.lock().unwrap()[0].sidecar, "cocoon");

	assert_eq!(
		transport.offline.lock().unwrap()[0].parameters,
		serde_json::json!({ "method": "offline-method" })
	);
}

#[tokio::test]
async fn Reconnected_Transport_Delivers_Next_Job_Directly() {
	let transport = Arc::new(FakeTransport::new());

	transport.set_connected(false);

	let proactor = proactor(&transport, config(8, 8, 2));

	proactor.submit(job("cocoon", "offline-method"));

	wait_until(|| proactor.metrics().queued_offline.Value() == 1).await;

	transport.set_connected(true);

	proactor.submit(job("cocoon", "online-method"));

	wait_until(|| proactor.metrics().delivered.Value() == 1).await;

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.submitted.Value(), 2);

	assert_eq!(snapshot.queued_offline.Value(), 1);

	assert_eq!(snapshot.delivered.Value(), 1);

	assert_eq!(snapshot.failed.Value(), 0);

	assert_eq!(snapshot.pending.Value(), 0);

	assert_eq!(transport.delivered_methods(), vec!["online-method"]);

	assert_eq!(transport.offline_methods(), vec!["offline-method"]);

	assert_eq!(transport.calls(), 1);
}
