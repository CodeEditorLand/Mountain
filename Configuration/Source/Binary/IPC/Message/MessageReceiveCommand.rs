//! # LibraryMountain::Binary::IPC::Message::MessageReceiveCommand: receive IPC messages
//!
//! ## Contract
//!
//! - `MountainIPCReceiveMessage(app_handle, message) -> Result<Value, String>`:
//!   parses `message` into the expected structure, delegates to
//!   `TauriIPCServer::mountain_ipc_receive_message` and returns `Value::Null`.
//! - Refuses unparseable messages or handler failures with error strings
//!   (mechanism: `Result`, `M!`).
//! - With `ReactorObservation`, records the envelope outcome through
//!   `IPC::ReactorObservation::Record::Notification` with the static command
//!   name `BinaryIPC:MessageReceiveCommand`; the returned `Result` and its
//!   error are unchanged.
//!
//! ## Limits
//!
//! - Does not inspect or retry failed messages.

/// Parses a JSON message from Wind and delegates it to the Tauri IPC server;
/// returns `null` on success.
///
/// # Errors
///
/// Returns an error if the message cannot be parsed into the expected
/// structure or the server rejects it.
#[tauri::command]
pub async fn MountainIPCReceiveMessage(
	app_handle:AppHandle,

	message:Value,
) -> Result<Value, String> {

	#[cfg(not(feature = "ReactorObservation"))]
	{
		crate::IPC::TauriIPCServer::Server::MountainIPCReceiveMessage::mountain_ipc_receive_message(
			app_handle,

			M!(serde_json::from_value(message) |> Text)?,
		)
		.await?;

		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"BinaryIPC:MessageReceiveCommand",
			),
		)
	}

	#[cfg(feature = "ReactorObservation")]
	{
		let Outcome:Result<Value, String> = async move {
			crate::IPC::TauriIPCServer::Server::MountainIPCReceiveMessage::mountain_ipc_receive_message(
				app_handle,

				M!(serde_json::from_value(message) |> Text)?,
			)
			.await?;

			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"BinaryIPC:MessageReceiveCommand",
				),
			)
		}
		.await;

		crate::IPC::ReactorObservation::Record::Notification(
			"BinaryIPC:MessageReceiveCommand",

			Outcome.is_ok(),
		);

		Outcome
	}
}

use serde_json::Value;

use tauri::AppHandle;
