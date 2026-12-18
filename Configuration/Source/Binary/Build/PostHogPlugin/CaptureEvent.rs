//! # Mountain::Binary::Build::PostHogPlugin::CaptureEvent
//!
//! ## What this is
//!
//! Captures a named PostHog event with optional properties, stamping the
//! standard Mountain identity (`$app`, `$app_version`, `$build_mode`,
//! `$component`) before merging caller props.
//!
//! ## What it refuses
//!
//! - Any capture when capture is not allowed or the client is uninitialised:
//!   returns early.

use crate::Binary::Build::PostHogPlugin::{CaptureAllowed, Client, DistinctID};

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
