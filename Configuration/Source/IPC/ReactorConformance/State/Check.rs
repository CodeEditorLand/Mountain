//! # LibraryMountain::IPC::ReactorConformance::State::Check: one behavioural state-reactor check
//!
//! ## Contract
//!
//! - `Fn(Name, Endpoint, Family, Body)` runs `Body`; a normal return records
//!   `Passed`, a panic records `Failed` with the panic message.
//! - The check name is `"{Endpoint}/{Name}"`, the endpoint is `Endpoint` and
//!   the family is `Family`.
//!
//! ## Limits
//!
//! - The oracle is the documented reactor semantics encoded in each check's
//!   assertions; it is not a comparison with the compiled-out default
//!   implementation.
//! - A caught panic still prints through the process panic hook; checks are
//!   expected to pass and only report a failure when the reactor drifts.

/// Runs one behavioural state check and converts a panic into `Failed`.
pub fn Fn(
	Name: &str,

	Endpoint: &str,

	Family: &str,

	Body: impl FnOnce(),
) -> Conformance_Check {
	let Check_Name = format!("{Endpoint}/{Name}");

	match std::panic::catch_unwind(std::panic::AssertUnwindSafe(Body)) {
		Ok(()) => Conformance_Check::Passed(Check_Name, Endpoint, Family),

		Err(Payload) => {
			Conformance_Check::Failed(
				Check_Name,
				Endpoint,
				Family,
				if let Some(Text) = Payload.downcast_ref::<&str>() {
					(*Text).to_string()
				} else if let Some(Text) = Payload.downcast_ref::<String>() {
					Text.clone()
				} else {
					"state check panicked without a message".to_string()
				},
			)
		},
	}
}

use Reactor::Conformance::Check::Check as Conformance_Check;
