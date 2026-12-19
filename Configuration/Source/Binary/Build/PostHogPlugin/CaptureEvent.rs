//! # Mountain::Binary::Build::PostHogPlugin::CaptureEvent: event emitter
//!
//! ## Contract
//!
//! - `Fn(<EventName>, <Properties>)`: captures a named event with the
//!   standard properties `$app = "fcd"`, `$app_version = "0.0.1"`,
//!   `$build_mode = "debug"` and `$component = "mountain"`, then inserts each
//!   caller property.
//! - Refuses capture when `CaptureAllowed::Fn()` is false (mechanism: early
//!   `if` return) or when `Client::Instance` is unset (mechanism: `M!`
//!   `Let_Some` early return).
//!
//! ## Limits
//!
//! - Ignores the result of `Client::capture`.
//! - Property keys supplied by callers may overlap the standard properties;
//!   insertion order is the posthog-rs behaviour.
//! - The standard identity values are hard-coded.

use crate::Binary::Build::PostHogPlugin::{CaptureAllowed, Client, DistinctID};

/// Captures one PostHog event with optional string properties when capture is
/// allowed.
pub fn Fn(EventName:&str, Properties:Option<Vec<(&str, &str)>>) {
	if !CaptureAllowed::Fn() {
		return;
	}

	let C = M!(Let_Some(Client::Instance.get(), C, {
		return;
	}));

	let mut Event = posthog_rs::Event::new(EventName, &DistinctID::Fn());

	let _ = Event.insert_prop("$app", "fcd");

	let _ = Event.insert_prop("$app_version", "0.0.1");

	let _ = Event.insert_prop("$build_mode", "debug");

	let _ = Event.insert_prop("$component", "mountain");

	match Properties {
		Some(Props) => {
			for (Key, Value) in Props {
				let _ = Event.insert_prop(Key, Value);
			}
		},

		None => {},
	}

	let _ = C.capture(Event);
}
