//! # LibraryMountain::IPC::ReactorCoverage::Rules::Discard: explicit discard/no-op rows
//!
//! ## Contract
//!
//! - `Fn()` MUST return a prefix `DiscardAck` rule for every
//!   `Common::IPC::Channel::Route::Swallow` row whose kind is `Discard`,
//!   normalized by stripping a trailing `*` or keeping the `prefix:` form;
//!   duplicate prefixes MUST appear once, in table order.
//! - `Fn()` MUST then add the documented `NOTIFICATION_DISCARDS` rows, each a
//!   prefix `DiscardAck` rule requiring `Flags::NOTIFICATION`, so a
//!   request-shaped method is never discarded by those rows.
//! - `NOTIFICATION_DISCARDS` documents each explicit prefix:
//!   `telemetryAppender:` (telemetry appender log/flush events),
//!   `customEndpointTelemetry:` (telemetry publicLog events) and `logger:`
//!   (logger log-level/flush events). The `logger:` row only matches when
//!   `Shape::IsNotification` marks the method as an event.
//!
//! ## Limits
//!
//! - Only explicit rows are discarded; an unknown request never matches a
//!   notification-only row and falls through to `Unavailable`.
//! - Swallow `Discard` rows are explicit provider policy and apply regardless
//!   of the notification heuristic.

use Reactor::Coverage::{Decision, Flags, Rule};

/// Explicit notification-only discard prefixes with their documented reasons.
pub const NOTIFICATION_DISCARDS:&[(&str, &str)] = &[
	(
		"telemetryAppender:",

		"Telemetry appender log/flush events are high-frequency fire-and-forget calls",
	),

	(
		"customEndpointTelemetry:",

		"Custom endpoint telemetry publicLog events are fire-and-forget calls",
	),

	(
		"logger:",

		"Logger event methods (log/info/debug/trace/warn/error/critical/flush) are fire-and-forget calls",
	),
];

/// Build the explicit discard rules.
pub fn Fn() -> Vec<Rule> {

	let mut rules = Vec::new();

	let mut seen:Vec<&'static str> = Vec::new();

	for &(channel, kind, _owner) in Common::IPC::Channel::Route::Swallow {
		if kind != "Discard" {
			continue;
		}

		let prefix = channel.trim_end_matches('*');

		if prefix.is_empty() || seen.contains(&prefix) {
			continue;
		}

		seen.push(prefix);

		match channel.ends_with('*') || channel.ends_with(':') {
			true => {
				rules.push(Rule::prefix(
					prefix,

					Decision::DiscardAck,

					"Common Route::Swallow Discard row",
				));
			},

			false => {
				rules.push(Rule::exact(
					channel,

					Decision::DiscardAck,

					"Common Route::Swallow Discard row",
				));
			},
		}
	}

	for &(prefix, reason) in NOTIFICATION_DISCARDS {
		rules.push(
			Rule::prefix(prefix, Decision::DiscardAck, reason)
				.requiring(Flags::NOTIFICATION),
		);
	}

	rules
}
