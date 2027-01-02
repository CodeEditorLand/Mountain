//! # LibraryMountain::IPC::ReactorCoverage::Rules::Discard: explicit discard/no-op rows
//!
//! ## Contract
//!
//! - `Fn()` MUST return a prefix `DiscardAck` rule for every
//!   `Common::IPC::Channel::Route::Swallow` row whose kind is `Discard`,
//!   normalized by stripping a trailing `*` or keeping the `prefix:` form;
//!   duplicate prefixes MUST appear once, in table order.
//! - `Fn()` MUST then add one namespace `DiscardAck` rule requiring
//!   `Flags::NOTIFICATION` for every telemetry namespace derived from the
//!   generated Common channel policy wires (`Common::Generated::
//!   TransportPolicy::CHANNEL_POLICIES` namespaces whose name contains
//!   `telemetry`) and one for the `logger` namespace; no hand prefix list is
//!   authored here. A request-shaped method is never discarded by those rows,
//!   and the `logger` rule only matches when `IPC::Notification::Fn` marks the
//!   method as an event.
//!
//! ## Limits
//!
//! - Only explicit rows are discarded; an unknown request never matches a
//!   notification-only row and falls through to `Unavailable`.
//! - Swallow `Discard` rows are explicit provider policy and apply regardless
//!   of the notification heuristic.

use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::Flags::Flags;
use Reactor::Coverage::Rule::Rule;

/// Build the explicit discard rules.
pub fn Fn() -> Vec<Rule> {
	let mut rules = Vec::new();

	let mut seen: Vec<&'static str> = Vec::new();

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

	// Telemetry notification namespaces derived from the generated Common
	// channel policy wires: every generated wire namespace whose name contains
	// `telemetry` is discarded only when the method is a notification.
	let mut seen_namespaces: Vec<&'static str> = Vec::new();

	for Policy in Common::Generated::TransportPolicy::CHANNEL_POLICIES {
		let Some((namespace, _)) = Policy.Wire.split_once(':') else {
			continue;
		};

		if !crate::IPC::Notification::Is_Telemetry_Namespace(namespace) {
			continue;
		}

		if seen_namespaces.contains(&namespace) {
			continue;
		}

		seen_namespaces.push(namespace);

		rules.push(
			Rule::namespace(
				namespace,
				Decision::DiscardAck,
				"Generated telemetry namespace: fire-and-forget notification events",
			)
			.requiring(Flags::NOTIFICATION),
		);
	}

	// Logger event methods are fire-and-forget notifications; the single
	// notification owner decides which logger methods are events.
	rules.push(
		Rule::namespace(
			"logger",
			Decision::DiscardAck,
			"Logger event methods are fire-and-forget notifications",
		)
		.requiring(Flags::NOTIFICATION),
	);

	rules
}