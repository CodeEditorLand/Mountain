//! # LibraryMountain::IPC::ReactorConformance::VSCode::Check: one VS Code-oracle check
//!
//! ## Contract
//!
//! - `Fn(Name, Surface, Family, Body)` runs `Body`; a normal return records
//!   `Passed`, a panic records `Failed` with the panic message.
//! - The check name is `"{Surface}/{Name}"`, the surface is `Surface` and the
//!   family is `Family`.
//! - `Windows_Only(Name, Surface, Family, Body)` behaves like `Fn` on Windows
//!   and records one `Unsupported` check on other platforms.
//!
//! ## Limits
//!
//! - The oracle is the cited VS Code expected value encoded in each check's
//!   assertions, not a comparison with a compiled-out implementation.
//! - A caught panic still prints through the process panic hook; checks are
//!   expected to pass except in the gap-inventory suites.

use Reactor::Conformance::Check as Conformance_Check;

/// Runs one behavioural VS Code-oracle check and converts a panic into
/// `Failed`.
pub fn Fn(
	Name:&str,

	Surface:&str,

	Family:&str,

	Body:impl FnOnce(),
) -> Conformance_Check {

	let Check_Name = format!("{Surface}/{Name}");

	match std::panic::catch_unwind(std::panic::AssertUnwindSafe(Body)) {
		Ok(()) => Conformance_Check::Passed(Check_Name, Surface, Family),

		Err(Payload) => {
			Conformance_Check::Failed(
				Check_Name,

				Surface,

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
	Name:&str,

	Surface:&str,

	Family:&str,

	Body:impl FnOnce(),
) -> Conformance_Check {

	if cfg!(windows) {
		Fn(Name, Surface, Family, Body)
	} else {
		Conformance_Check::Unsupported(
			format!("{Surface}/{Name}"),

			Surface,

			Family,

			"VS Code Windows path-spelling oracle is not applicable on this platform",
		)
	}
}
