//! # LibraryMountain::IPC::ReactorConformance::VSCode::Check: one VS Code-oracle check
//!
//! ## Contract
//!
//! - `Fn(Name, Endpoint, Family, Body)` runs `Body`; a normal return records
//!   `Passed`, a panic records `Failed` with the panic message.
//! - The check name is `"{Endpoint}/{Name}"`, the endpoint is `Endpoint` and
//!   the family is `Family`.
//! - `Windows_Only(Name, Endpoint, Family, Body)` behaves like `Fn` on Windows
//!   and records one `Unsupported` check on other platforms.
//!
//! ## Limits
//!
//! - The oracle is the cited VS Code expected value encoded in each check's
//!   assertions, not a comparison with a compiled-out implementation.
//! - A caught panic still prints through the process panic hook; checks are
//!   expected to pass except in the gap-inventory suites.

/// Runs one behavioural VS Code-oracle check and converts a panic into
/// `Failed`.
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
					"VS Code oracle check panicked without a message"
						.to_string()
				},
			)
		},
	}
}

/// Runs a Windows-only path-spelling check; other platforms record one
/// `Unsupported` check.
pub fn Windows_Only(
	Name: &str,

	Endpoint: &str,

	Family: &str,

	Body: impl FnOnce(),
) -> Conformance_Check {
	if cfg!(windows) {
		Fn(Name, Endpoint, Family, Body)
	} else {
		Conformance_Check::Unsupported(
			format!("{Endpoint}/{Name}"),
			Endpoint,
			Family,
			"VS Code Windows path-spelling oracle is not applicable on this platform",
		)
	}
}

use Reactor::Conformance::Check::Check as Conformance_Check;
