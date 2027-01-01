//! # LibraryMountain::Environment::Runtime::DebugProvider::SendCommand: DAP command forwarding
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <SessionID>, <Command>, <Arguments>) -> Result<Value,
//!   Error_Common::Enum>`: builds a DAP request `{seq, type: "request",
//!   command, arguments}`; when the session has a live stdin sender, frames it
//!   with `Content-Length`, registers a pending response keyed by the allocated
//!   DAP `seq` and awaits the correlated `response` for up to 15 s, returning
//!   it; otherwise, when the session has an ext-host debug adapter handle
//!   allocated by `StartDebugging` for an `implementation` adapter, sends
//!   `ExtHostDebugService.$sendDAMessage(handle, request)` (vanilla name) and
//!   awaits the response the same way; a session without either path falls back
//!   to the legacy `ExtHostDebug$sendDAPRequest` reverse-RPC to the owning
//!   sidecar (default `cocoon-main`, 15 s timeout).
//! - Refuses serialization failures and closed stdin channels (mechanism:
//!   `Result` returning `IPCError`); reverse-RPC errors are logged and
//!   returned.
//!
//! ## Limits
//!
//! - Allocates the DAP `seq` from `DebugState.NextDAPSequence` (ignoring
//!   `Arguments.seq`) so responses correlate unambiguously.
//! - A response that does not arrive within 15 s (or an adapter whose reader
//!   task never resolves it) cancels the pending waiter and returns the
//!   transport acknowledgement instead of blocking forever.

/// Forwards a DAP command to a debug session's adapter.
///
/// # Errors
///
/// Returns `IPCError` when serialization fails, the session's stdin channel is
/// closed, or the reverse-RPC request fails.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	SessionID:String,

	Command:String,

	Arguments:Value,
) -> Result<Value, Error_Common::ErrorCommon> {

	dev_log!(
		"exthost",

		"[DebugProvider] SendCommand for session '{}' (command: '{}', args: \
		 {:?})",
		SessionID,

		Command,

		Arguments
	);

	// Resolve the active session. Missing entries fall through to the
	// reverse-RPC path below so commands targeting an inline-impl
	// adapter (DebugAdapterInlineImplementation - JS-only adapters
	// running inside Cocoon) still reach their handler.
	let SessionEntry =
		Environment.ApplicationState.Feature.Debug.GetDebugSession(&SessionID);

	// DAP framing: producer must wrap the JSON message in a
	// `Content-Length: <n>\r\n\r\n<body>` header. The request shape
	// matches VS Code's `mainThreadDebugService.ts`:
	// `{ seq, type: "request", command, arguments }`. The seq is allocated
	// from `DebugState` so a response can be correlated by `request_seq`.
	let Debug = &Environment.ApplicationState.Feature.Debug;

	#[cfg(not(feature = "ReactorDebug"))]
	let RequestSeq = Debug.NextDAPSequence();

	#[cfg(feature = "ReactorDebug")]
	let RequestSeq = Debug.NextDAPSequence().await;

	let DAPRequest = json!({
		"arguments": M!(Arguments |> Key("arguments") |> Clone |> Or(Arguments.clone())),
		"command": Command,
		"seq": RequestSeq,
		"type": "request",
	});

	match SessionEntry.as_ref() {
		Some(Entry) => {
			match Entry.Body.StdinSender.Sender() {
				Some(Sender) => {
					let Body =
						serde_json::to_vec(&DAPRequest).map_err(|Error| {
							Error_Common::ErrorCommon::IPCError {
								Description:format!(
									"Failed to serialize DAP request for \
									 session {}: {}",
									SessionID, Error
								),
							}
						})?;

					let Header =
						format!("Content-Length: {}\r\n\r\n", Body.len());

					let mut Frame =
						Vec::with_capacity(Header.len() + Body.len());

					Frame.extend_from_slice(Header.as_bytes());

					Frame.extend_from_slice(&Body);

					#[cfg(not(feature = "ReactorDebug"))]
					let Receiver = Debug.RegisterPendingDAPRequest(RequestSeq);

					#[cfg(feature = "ReactorDebug")]
					let Receiver =
						Debug.RegisterPendingDAPRequest(RequestSeq).await;

					if let Err(Error) = Sender.send(Frame) {
						#[cfg(not(feature = "ReactorDebug"))]
						Debug.CancelPendingDAPRequest(RequestSeq);

						#[cfg(feature = "ReactorDebug")]
						Debug.CancelPendingDAPRequest(RequestSeq).await;

						return Err(Error_Common::ErrorCommon::IPCError {
							Description:format!(
								"Adapter stdin channel for session {} closed: \
								 {}",
								SessionID, Error
							),
						});
					}

					// stdio adapters reply asynchronously through the
					// stdout reader task, which resolves the pending waiter
					// (and still fans the response out on
					// `sky://debug/dap-message`). Wait for the correlated
					// response; a timeout falls back to the transport ack.
					match tokio::time::timeout(
						std::time::Duration::from_millis(15000),

						Receiver,
					)
					.await
					{
						Ok(Ok(Response)) => return Ok(Response),

						_ => {
							#[cfg(not(feature = "ReactorDebug"))]
							Debug.CancelPendingDAPRequest(RequestSeq);

							#[cfg(feature = "ReactorDebug")]
							Debug.CancelPendingDAPRequest(RequestSeq).await;

							return Ok(json!({
								"command": Command,
								"sessionId": SessionID,
								"success": true,
								"transport": "stdio",
							}));
						},
					}
				},

				None => {},
			}
		},

		None => {},
	}

	// No live stdin pipe: route into the owning sidecar.
	let TargetSidecar = SessionEntry
		.as_ref()
		.map(|E| E.Body.SideCarIdentifier.clone())
		.unwrap_or_else(|| "cocoon-main".to_string());

	// Inline-implementation adapters live inside the ext host. `StartDebugging`
	// starts them with `$startDASession` and records the numeric handle, so
	// forward the DAP message through the vanilla `$sendDAMessage` proxy.
	if let Some(AdapterHandle) = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugAdapterHandle(&SessionID)

	{
		let IPCProvider:Arc<dyn IPC::Provider::IPCProviderTrait> = Environment.Require();

		let SendMethod = format!(
			"{}$sendDAMessage",

			Target::Enum::ExtHostDebugService.GetTargetPrefix()
		);

		#[cfg(not(feature = "ReactorDebug"))]
		let Receiver = Debug.RegisterPendingDAPRequest(RequestSeq);

		#[cfg(feature = "ReactorDebug")]
		let Receiver = Debug.RegisterPendingDAPRequest(RequestSeq).await;

		match IPCProvider
			.SendNotificationToSideCar(
				TargetSidecar.clone(),

				SendMethod,

				json!([AdapterHandle, DAPRequest.clone()]),
			)
			.await
		{
			Ok(_) => {
				match tokio::time::timeout(
					std::time::Duration::from_millis(15000),

					Receiver,
				)
				.await
				{
					Ok(Ok(Response)) => return Ok(Response),

					_ => {
						#[cfg(not(feature = "ReactorDebug"))]
						Debug.CancelPendingDAPRequest(RequestSeq);

						#[cfg(feature = "ReactorDebug")]
						Debug.CancelPendingDAPRequest(RequestSeq).await;

						return Ok(json!({
							"command": Command,
							"sessionId": SessionID,
							"success": true,
							"transport": "exthost",
						}));
					},
				}
			},

			Err(Error) => {
				#[cfg(not(feature = "ReactorDebug"))]
				Debug.CancelPendingDAPRequest(RequestSeq);

				#[cfg(feature = "ReactorDebug")]
				Debug.CancelPendingDAPRequest(RequestSeq).await;

				dev_log!(
					"exthost",

					"warn: [DebugProvider] $sendDAMessage failed for \
					 session {}: {:?}",
					SessionID,

					Error
				);

				return Err(Error);
			},
		}
	}

	// Legacy fallback for sessions that have neither a stdin pipe nor an
	// ext-host adapter handle (for example `server` / `pipeServer` descriptors
	// awaiting connection wiring, or commands fired before
	// `RegisterDebugSession` has landed).
	let SendDAPMethod = format!(
		"{}$sendDAPRequest",

		Target::Enum::ExtHostDebug.GetTargetPrefix()
	);

	let IPCProvider:Arc<dyn IPC::Provider::IPCProviderTrait> = Environment.Require();

	match crate::Environment::Runtime::DebugProvider::SendDebugRequest::Fn(
		&IPCProvider,

		&TargetSidecar,

		&SendDAPMethod,

		json!([{
			"handle": Environment
				.ApplicationState
				.Feature
				.Debug
				.GetDebugAdapterHandle(&SessionID),
			"request": DAPRequest,
			"sessionId": SessionID,
		}]),

		15000,
	)
	.await
	{
		Ok(Response) => Ok(Response),

		Err(Error) => {
			dev_log!(
				"exthost",

				"warn: [DebugProvider] reverse-RPC SendCommand failed for \
				 session {}: {:?}",
				SessionID,

				Error
			);

			Err(Error)
		},
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};

use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
