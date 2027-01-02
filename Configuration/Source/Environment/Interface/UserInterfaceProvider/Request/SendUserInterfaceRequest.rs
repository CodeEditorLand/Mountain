//! # LibraryMountain::Environment::Interface::UserInterfaceProvider::Request::SendUserInterfaceRequest: sends a Mountain-origin UI request to the Sky (Tauri) frontend and waits for a response

/// Sends a Mountain-origin UI request to the Sky (Tauri) frontend and waits for
/// a response.
///
/// Used by the `UserInterfaceProvider` trait methods (`ShowMessage`,
/// `ShowQuickPick`, `ShowInputBox`) and by effect creators (`applyEdit`,
/// `showTextDocument`, `Task.Execute`, etc.) that need a blocking UI
/// interaction rather than a fire-and-forget emit.
///
/// Every frame emitted here is stamped `Origin::Mountain`: the stock renderer
/// owns raw ext-host UI frames directly over the native reply relay, so a
/// request that reaches Sky through this helper is a Mountain-origin effect
/// that Sky owns end to end and answers with the real user/stock result.
///
/// Generates a UUID request identifier, stores a `tokio::sync::oneshot::Sender`
/// in `ApplicationState.UI.PendingUserInterfaceRequest`, emits the event with
/// `{RequestIdentifier, Payload}`, and awaits the response with a 300-second
/// timeout. The frontend resolves it via `DispatchLogic::ResolveUIRequest`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails,
/// the response channel closes, or the timeout elapses. The pending entry is
/// removed on every failure path (emit failure, closed channel and timeout) so
/// a failed request cannot leak a dead sender in
/// `ApplicationState.UI.PendingUserInterfaceRequest`. An error delivered on
/// the channel is returned unchanged.
pub(crate) async fn Fn<TPayload: Serialize + Clone>(
	Environment: &MountainEnvironment,

	EventName: &str,

	Payload: TPayload,
) -> Result<Value, Error_Common::ErrorCommon> {
	SendWithOrigin(
		Environment,
		EventName,
		Payload,
		Common::IPC::Origin::Origin::Mountain,
	)
	.await
}

/// Sends a UI request to Sky carrying an explicit typed `OriginValue` stamp.
///
/// Callers that must be distinguished from Mountain-origin UI requests pass an
/// explicit `OriginValue`; the awaited command relay uses `Mountain` too.
pub(crate) async fn SendWithOrigin<TPayload: Serialize + Clone>(
	Environment: &MountainEnvironment,

	EventName: &str,

	Payload: TPayload,

	OriginValue: Common::IPC::Origin::Origin,
) -> Result<Value, Error_Common::ErrorCommon> {
	let RequestIdentifier = Hosted::Identity::UUID::Mint();

	let (Sender, Receiver) = tokio::sync::oneshot::channel();

	#[cfg(not(feature = "ReactorUIState"))]
	{
		let mut PendingRequestsGuard =
			Environment.ApplicationState.UI.PendingUserInterfaceRequest.lock();

		PendingRequestsGuard.insert(RequestIdentifier.clone(), Sender);
	}

	#[cfg(feature = "ReactorUIState")]
	Environment
		.ApplicationState
		.UI
		.AddPendingRequest(RequestIdentifier.clone(), Sender)
		.await;

	if let Err(Error) = Environment.ApplicationHandle.emit(
		EventName,
		UserInterfaceRequest {
			Payload,

			RequestIdentifier: RequestIdentifier.clone(),

			Origin: OriginValue.AsStr(),
		},
	) {
		#[cfg(not(feature = "ReactorUIState"))]
		Environment
			.ApplicationState
			.UI
			.PendingUserInterfaceRequest
			.lock()
			.remove(&RequestIdentifier);

		#[cfg(feature = "ReactorUIState")]
		Environment
			.ApplicationState
			.UI
			.RemovePendingRequest(&RequestIdentifier)
			.await;

		return Err(Error_Common::ErrorCommon::UserInterfaceInteraction {
			Reason: format!(
				"Failed to emit UI request '{}': {}",
				EventName,
				Error.to_string()
			),
		});
	}

	match timeout(Duration::from_secs(300), Receiver).await {
		Ok(Ok(Ok(Value))) => Ok(Value),

		Ok(Ok(Err(Error))) => Err(Error),

		Ok(Err(_)) => {
			#[cfg(not(feature = "ReactorUIState"))]
			Environment
				.ApplicationState
				.UI
				.PendingUserInterfaceRequest
				.lock()
				.remove(&RequestIdentifier);

			#[cfg(feature = "ReactorUIState")]
			Environment
				.ApplicationState
				.UI
				.RemovePendingRequest(&RequestIdentifier)
				.await;

			Err(Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason: format!(
					"UI response channel closed for request ID: {}",
					RequestIdentifier
				),
			})
		},

		Err(_) => {
			dev_log!(
				"window",
				"warn: [UserInterfaceProvider] UI request '{}' with ID {} \
				 timed out.",
				EventName,
				RequestIdentifier
			);

			#[cfg(not(feature = "ReactorUIState"))]
			let mut Guard = Environment
				.ApplicationState
				.UI
				.PendingUserInterfaceRequest
				.lock();

			#[cfg(not(feature = "ReactorUIState"))]
			Guard.remove(&RequestIdentifier);

			#[cfg(feature = "ReactorUIState")]
			Environment
				.ApplicationState
				.UI
				.RemovePendingRequest(&RequestIdentifier)
				.await;

			Err(Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason: format!(
					"UI request timed out for request ID: {}",
					RequestIdentifier
				),
			})
		},
	}
}

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	UserInterface::{
		DTO::{
			InputBox,
			OpenDialog,
			QuickPick,
			QuickPickItem,
			SaveDialog,
			Severity,
		},
		Provider,
	},
};
use async_trait::async_trait;
use serde::Serialize;
use serde_json::{Value, json};
use tauri::Emitter;
use tauri_plugin_dialog::{DialogExt, FilePath};
use tokio::time::{Duration, timeout};

use super::super::{
	super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Types::UserInterfaceRequest::TypesUserInterfaceRequest as UserInterfaceRequest,
};
use crate::dev_log;
