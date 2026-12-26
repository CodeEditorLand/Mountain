//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Set_Application_Badge::Fn: Set_Application_Badge

/// `nativeHost:setApplicationBadge(badge?, options?)`: sets the dock badge
/// count for a numeric badge or numeric string, the label for a non-numeric
/// string, and clears both when the badge is absent, `null`, or unusable.
///
/// Returns `null` without touching the badge when there is no `main` window;
/// the `options` argument is ignored.
pub fn Fn(
	ApplicationHandle:&AppHandle,

	Arguments:&[Value],
) -> Result<Value, String> {

	let Window = match ApplicationHandle.get_webview_window("main") {
		Some(Window) => Window,

		None => {
			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"NativeHost:WindowExtras",
				),
			);
		},
	};

	let Badge = Arguments.first().and_then(|Each| {
		match Each {
			Value::Null => None,

			Value::Number(Number) => {
				Number.as_i64().map(|Count| (Some(Count), None))
			},

			Value::String(Text) => {
				Some(match Text.parse::<i64>() {
					Ok(Count) => (Some(Count), None),

					Err(_) => (None, Some(Text.clone())),
				})
			},

			Value::Object(Map) => {
				match Map.get("badge") {
					Some(Value::Number(Number)) => {
						Number.as_i64().map(|Count| (Some(Count), None))
					},

					Some(Value::String(Text)) => {
						Some(match Text.parse::<i64>() {
							Ok(Count) => (Some(Count), None),

							Err(_) => (None, Some(Text.clone())),
						})
					},

					_ => None,
				}
			},

			_ => None,
		}
	});

	match Badge {
		Some((Count, Label)) => {
			let _ = Window.set_badge_count(Count);

			#[cfg(target_os = "macos")]
			let _ = Window.set_badge_label(Label);

			#[cfg(not(target_os = "macos"))]
			let _ = Label;
		},

		None => {
			let _ = Window.set_badge_count(None);

			#[cfg(target_os = "macos")]
			let _ = Window.set_badge_label(None);
		},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New(
			"NativeHost:WindowExtras",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};
