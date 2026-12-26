//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify: best-effort Cocoon notification helper
//!
//! ## Contract
//!
//! - `Detail(Submitted)` MUST return `None` for the accepted outcomes
//!   (`Queued`/`Delivered`) and `Some("<detail> (kind=<kind>)")` for every
//!   other outcome, clipping the detail to `DETAIL_LIMIT` bytes on a UTF-8
//!   character boundary with a trailing `…` when truncated.
//! - `Notify(Sidecar, Method, Payload)` MUST submit one fire-and-forget
//!   notification to `Environment::Transport::IPCProvider::ReactorBestEffort::
//!   Submit::Fn` with the sidecar, method and payload verbatim (no wire-name or
//!   payload rewrite), and MUST log a `dev_log!` warning carrying the sidecar,
//!   method and `Detail` for a non-accepted outcome.
//! - `Notify` MUST NOT await delivery and MUST NOT panic outside a Tokio
//!   runtime: the proactor returns `Outcome::Degraded`, which `Detail` reports.
//!
//! ## Limits
//!
//! - The module is declared only under `ReactorBestEffort`; callers keep the
//!   original direct `SendNotification::Fn(...).await` path behind
//!   `#[cfg(not(feature = "ReactorBestEffort"))]`.
//! - `dev_log!` is compiled out of release builds; the durable observation is
//!   the proactor's bounded `ReactorBestEffort::Diagnostics` counters and gap
//!   ring.
//! - Ordering is per-sidecar FIFO in the proactor lane, not global across
//!   sidecars.

use ::Reactor::BestEffort::Outcome;

/// Maximum bytes retained for a non-accepted notification's detail text.
pub const DETAIL_LIMIT:usize = 160;

/// Describe a non-accepted best-effort notification outcome with bounded
/// diagnostics, or `None` when the proactor accepted it
/// (`Queued`/`Delivered`).
pub fn Detail(Submitted:&Outcome<()>) -> Option<String> {
	match Submitted {
		Outcome::Queued { .. } | Outcome::Delivered { .. } => None,

		Other => {
			let Detail = Other.detail().unwrap_or("notification not accepted");

			let mut End = Detail.len().min(DETAIL_LIMIT);

			while End > 0 && !Detail.is_char_boundary(End) {
				End -= 1;
			}

			let Clipped = if End < Detail.len() {
				format!("{}…", &Detail[..End])
			} else {
				Detail.to_string()
			};

			Some(format!("{} (kind={})", Clipped, Other.kind()))
		},
	}
}

/// Submit one fire-and-forget Cocoon notification to the bounded best-effort
/// proactor and log any non-accepted outcome with its bounded detail and kind.
pub fn Notify(Sidecar:&str, Method:&str, Payload:serde_json::Value) {
	let Submitted =
		crate::Environment::Transport::IPCProvider::ReactorBestEffort::Submit::Fn(
			Sidecar.to_string(),

			Method.to_string(),

			Payload,
		);

	if let Some(Detail) = Detail(&Submitted) {
		crate::dev_log!(
			"ipc",
			"warn: [Vine] sidecar '{}' notification '{}' not accepted: {}",
			Sidecar,
			Method,
			Detail
		);
	}
}

#[cfg(test)]
mod Test {
	use ::Reactor::BestEffort::Outcome;

	use super::{DETAIL_LIMIT, Detail};

	#[test]
	fn accepted_outcomes_are_silent() {
		assert!(Detail(&Outcome::queued(())).is_none());

		assert!(Detail(&Outcome::delivered(())).is_none());
	}

	#[test]
	fn non_accepted_outcomes_report_kind_and_detail() {
		let Degraded = Detail(&Outcome::degraded(
			(),
			"no Tokio runtime; notification not scheduled",
		))
		.expect("degraded outcome must be reported");

		assert!(Degraded.contains("no Tokio runtime"));

		assert!(Degraded.contains("kind=degraded"));

		let Dropped = Detail(&Outcome::dropped("lane overflow"))
			.expect("dropped outcome must be reported");

		assert!(Dropped.contains("lane overflow"));

		assert!(Dropped.contains("kind=dropped"));

		let Skipped = Detail(&Outcome::skipped("empty sidecar"))
			.expect("skipped outcome must be reported");

		assert!(Skipped.contains("empty sidecar"));

		assert!(Skipped.contains("kind=skipped"));

		let Failed = Detail(&Outcome::<()>::failed("transport closed", 2))
			.expect("failed outcome must be reported");

		assert!(Failed.contains("transport closed"));

		assert!(Failed.contains("kind=failed"));
	}

	#[test]
	fn overlong_detail_is_clipped_on_a_character_boundary() {
		let Long = "é".repeat(DETAIL_LIMIT);

		let Failed = Detail(&Outcome::<()>::failed(Long, 1))
			.expect("failed outcome must be reported");

		assert!(Failed.ends_with("… (kind=failed)"));

		let Body = Failed
			.strip_suffix(" (kind=failed)")
			.and_then(|Text| Text.strip_suffix('…'))
			.expect("clipped body keeps the ellipsis");

		assert!(Body.len() <= DETAIL_LIMIT);

		assert!(Body.len() < DETAIL_LIMIT * 2);

		assert!(Body.chars().all(|Character| Character == 'é'));
	}
}
