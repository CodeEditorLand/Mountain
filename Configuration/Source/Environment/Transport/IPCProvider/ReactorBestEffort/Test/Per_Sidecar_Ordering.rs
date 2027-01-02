//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Per_Sidecar_Ordering: each lane is FIFO under interleaved submissions
//!
//! ## Contract
//!
//! - Interleaved submissions to two sidecars MUST deliver each sidecar's jobs
//!   in submission order, with one worker per lane.
//! - Every submitted job MUST be delivered exactly once.
//!
//! ## Limits
//!
//! - Global interleaving between sidecars is unspecified; only per-sidecar
//!   order is asserted.

#[tokio::test]
async fn Per_Sidecar_Order_Is_Fifo() {
	let transport = Arc::new(FakeTransport::new());

	let proactor = proactor(&transport, config(16, 8, 1));

	for index in 0..4 {
		proactor.submit(job("alpha", &format!("a-{index}")));

		proactor.submit(job("beta", &format!("b-{index}")));
	}

	wait_until(|| proactor.metrics().delivered.Value() == 8).await;

	let delivered = transport.delivered.lock().unwrap();

	let alpha: Vec<String> = delivered
		.iter()
		.filter(|job| job.sidecar == "alpha")
		.map(|job| job.method.clone())
		.collect();

	let beta: Vec<String> = delivered
		.iter()
		.filter(|job| job.sidecar == "beta")
		.map(|job| job.method.clone())
		.collect();

	assert_eq!(alpha, vec!["a-0", "a-1", "a-2", "a-3"]);

	assert_eq!(beta, vec!["b-0", "b-1", "b-2", "b-3"]);

	assert_eq!(delivered.len(), 8);

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.submitted.Value(), 8);

	assert_eq!(snapshot.delivered.Value(), 8);

	assert_eq!(snapshot.pending.Value(), 0);

	assert_eq!(snapshot.dropped.Value(), 0);

	assert_eq!(snapshot.failed.Value(), 0);
}

#[tokio::test]
async fn Single_Sidecar_Retains_Submission_Order() {
	let transport = Arc::new(FakeTransport::new());

	let proactor = proactor(&transport, config(8, 8, 1));

	for index in 0..8 {
		proactor.submit(job("cocoon", &format!("m-{index}")));
	}

	wait_until(|| proactor.metrics().delivered.Value() == 8).await;

	assert_eq!(
		transport.delivered_methods(),
		vec!["m-0", "m-1", "m-2", "m-3", "m-4", "m-5", "m-6", "m-7"]
	);
}

use std::sync::Arc;

use super::Support::{FakeTransport, config, job, proactor, wait_until};
