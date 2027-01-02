//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::RecordRequestSpan: emits the request span with the given outcome

/// Emits the request span with the given outcome.
pub(crate) fn Fn(
	SideCarIdentifier: &str,

	Method: &str,

	Start: u64,

	Outcome: &str,
) {
	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::IPCSideCarRequest.ID(),
		Start,
		&[
			(
				Common::Generated::TelemetrySchema::OTelAttributes::SideCar,
				SideCarIdentifier
			),
			(
				Common::Generated::TelemetrySchema::OTelAttributes::Method,
				Method
			),
			(
				Common::Generated::TelemetrySchema::OTelAttributes::Outcome,
				Outcome
			),
		]
	);
}

use std::sync::{
	Arc,
	Mutex,
	OnceLock,
	atomic::{AtomicU64, Ordering},
};

use Common::{
	Error::Common as Error_Common,
	IPC,
	IPC::Provider::IPCProviderTrait as _,
};
use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot, watch};
use Vine::Client;

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
