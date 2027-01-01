//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Set_Application_Badge::Fn: Set_Application_Badge

/// `nativeHost:setApplicationBadge(badge?, options?)`: sets the dock badge
/// count for a numeric badge or numeric string, the label for a non-numeric
/// string, and clears both when the badge is absent, `null`, or unusable.
///
/// On Windows the count is rendered as a 32x32 RGBA taskbar overlay icon
/// through `WebviewWindow::set_overlay_icon`; a non-numeric label is drawn
/// with the built-in pixel font when every character has a glyph (digits,
/// ASCII letters and common symbols) and otherwise falls back to a white
/// centre dot. `<= 0` or an empty label removes the overlay. On macOS the
/// count and label go through `set_badge_count`/`set_badge_label`; other Unix
/// hosts use `set_badge_count` only.
///
/// Returns `null` without touching the badge when there is no `main` window;
/// the `options` argument is ignored.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	Arguments: &[Value],
) -> Result<Value, String> {
	let Window = match ApplicationHandle.get_webview_window("main") {
		Some(Window) => Window,

		None => {
			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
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

	match &Badge {
		Some((Count, Label)) => {
			let _ = Window.set_badge_count(*Count);

			#[cfg(target_os = "macos")]
			let _ = Window.set_badge_label(Label.clone());

			#[cfg(target_os = "windows")]
			{
				let _ = Window.set_overlay_icon(match Count {
					Some(Number) if *Number > 0 => {
						let (RGBA, Width, Height) =
							super::Badge_Overlay::Count(*Number);

						Some(tauri::image::Image::new_owned(
							RGBA, Width, Height,
						))
					},

					_ => {
						match Label {
							Some(Text) if !Text.is_empty() => {
								let (RGBA, Width, Height) =
									super::Badge_Overlay::Text(Text);

								Some(tauri::image::Image::new_owned(
									RGBA, Width, Height,
								))
							},

							_ => None,
						}
					},
				});
			}

			#[cfg(not(any(target_os = "macos", target_os = "windows")))]
			let _ = Label;
		},

		None => {
			let _ = Window.set_badge_count(None);

			#[cfg(target_os = "macos")]
			let _ = Window.set_badge_label(None);

			#[cfg(target_os = "windows")]
			let _ = Window.set_overlay_icon(None);
		},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:WindowExtras",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
