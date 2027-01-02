//! # LibraryMountain::IPC::ReactorConformance::Providers::ProtocolProactor: provider protocol proactor checks
//!
//! ## Contract
//!
//! - `Checks(Family)` builds the two `Providers::ProtocolProactor` behavioural
//!   checks in report order: `protocol-admission-delivery-and-gaps` and
//!   `protocol-cancel-timeout-and-completion-routing`, on endpoint
//!   `"Providers::ProtocolProactor"` and the supplied family.
//! - The checks exercise fresh proactor runtimes with fake protocol invokers:
//!   admission and delivery, structured pre-admission gaps, fallback
//!   delegation, cancellation, timeout and completion-event routing carrying
//!   the protocol key.
//!
//! ## Limits
//!
//! - These are behavioural checks of the protocol catalog and proactor only.
//!   They use fake invokers and no sidecar, gRPC connection, Tauri application
//!   or live extension host.

pub mod AdmissionDeliveryAndGaps;

pub mod CancelTimeoutAndCompletionRouting;

/// Builds every protocol proactor check in report order.
pub fn Checks(Family: &str) -> Vec<Conformance_Check> {
	let Endpoint = "Providers::ProtocolProactor";

	vec![
		AdmissionDeliveryAndGaps::Fn(Endpoint, Family),
		CancelTimeoutAndCompletionRouting::Fn(Endpoint, Family),
	]
}

use Reactor::Conformance::Check::Check as Conformance_Check;