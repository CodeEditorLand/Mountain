//! # LibraryMountain::IPC::ReactorCoverage::Rules::Alias: alias rules from Common Route::Alias
//!
//! ## Contract
//!
//! - `Fn()` MUST return one `Rule::namespace(channel, Decision::Alias(prefix),
//!   ...)` per `Common::IPC::Channel::Route::Alias` row, in table order.
//! - Each rule MUST have `Certain` confidence and the reason `"Common
//!   Route::Alias: channel id maps to a Mountain wire prefix"`.
//!
//! ## Limits
//!
//! - Read-only reuse of the Common alias table; no alias is duplicated here.
//! - The rule classifies as `Alias(prefix)`; `Dispatch::Alias` decides whether
//!   the target can be delegated or returns a structured error.

use Reactor::Coverage::Confidence::Confidence;
use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::Rule::Rule;

/// Build the alias rules from the Common Route::Alias table.
pub fn Fn() -> Vec<Rule> {
	Common::IPC::Channel::Route::Alias
		.iter()
		.map(|&(channel, prefix)| {
			Rule::namespace(
				channel,
				Decision::Alias(prefix),
				"Common Route::Alias: channel id maps to a Mountain wire prefix",
			)
			.with_confidence(Confidence::Certain)
		})
		.collect()
}