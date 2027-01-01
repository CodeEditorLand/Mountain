//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Notification::NotificationEndProgress: end a notification progress item
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Arguments>) -> Result<Value, String>`: handles
//!   wire method `notification:endProgress`; emits Sky
//!   `NotificationProgressEnd` (`sky://notification/progress-end`) with `{ id
//!   }` from argument 0 and returns `null`.
//! - `MUST` return `null` even when the emit fails (mechanism: emit result
//!   discarded with `let _`).
//!
//! ## Limits
//!
//! - A missing or non-string id becomes the empty string (mechanism:
//!   `ArgString`).
//! - Does not verify that the id belongs to an active progress item.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Emits the progress-end event for the id in argument 0.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let ID = ArgString(&Arguments, 0);

	// With `ReactorNotificationProgress` the actor flushes any pending
	// coalesced update before the end event and removes the active item.
	// `false` keeps the legacy inline emit for ids the actor does not own (or
	// a closed actor).
	#[cfg(feature = "ReactorNotificationProgress")]
	{
		if !crate::IPC::NotificationProgress::End(
			&ApplicationHandle,

			ID.clone(),
		)
		.await
		{
			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&ApplicationHandle,

				SkyEvent::Enum::NotificationProgressEnd.AsStr(),

				json!({ "id": ID }),
			);
		}
	}

	#[cfg(not(feature = "ReactorNotificationProgress"))]
	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&ApplicationHandle,

		SkyEvent::Enum::NotificationProgressEnd.AsStr(),

		json!({ "id": ID }),
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:NotificationEndProgress",
		),
	)
}

use serde_json::{Value, json};

use tauri::AppHandle;

use Common::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString;
